use super::pieces;
use crate::world::{Block, Quest, World};
use std::collections::BTreeMap;

const CHANGES: &str = "diff";
const NEXT: &str = "@@";

pub struct Solved {
    pub path: String,
    pub shipped: String,
    pub solved: String,
}

fn changes(quest: &Quest) -> impl Iterator<Item = (String, &str)> {
    quest.brief.solution.iter().filter_map(|block| {
        let Block::Code { tag, body } = block else { return None };
        let path = match (&quest.package, tag.trim_prefix(CHANGES).trim()) {
            (Some(folder), file) if !file.is_empty() => format!("{folder}/{file}"),
            _ => quest.open.clone(),
        };
        Some((path, body.as_str()))
    })
}

pub fn solution(world: &World, quest: &Quest) -> Result<Vec<Solved>, String> {
    let shares_files = |other: &&Quest| quest.is_staged() && other.package == quest.package && other.id != quest.id;
    let region = world.region_of(quest).quests.iter();
    let earlier = region.take_while(|other| other.id != quest.id).filter(shares_files);
    let mut files: BTreeMap<String, String> = BTreeMap::new();
    let mut found: Vec<Solved> = Vec::new();
    for step in earlier.chain([quest]) {
        for piece in pieces(world, step).map_err(|problem| problem.to_string())? {
            let text = || String::from_utf8_lossy(&piece.data).replace("\r\n", "\n");
            files.entry(piece.path).or_insert_with(text);
        }
        found.clear();
        for (path, body) in changes(step) {
            let shipped = files.remove(&path).unwrap_or_default();
            let solved = changed(&shipped, body).map_err(|problem| format!("{path}: {problem}"))?;
            files.insert(path.clone(), solved.clone());
            match found.iter_mut().find(|file| file.path == path) {
                Some(file) => file.solved = solved,
                None => found.push(Solved { path, shipped, solved }),
            }
        }
    }
    Ok(found)
}

#[cfg(test)]
pub fn solve(quest: &Quest) -> Result<(), String> {
    for (path, body) in changes(quest) {
        let target = super::exercises().join(&path);
        let starter = std::fs::read_to_string(&target).unwrap_or_default();
        let solved = changed(&starter, body).map_err(|problem| format!("{path}: {problem}"))?;
        super::workspace::write(&target, solved.as_bytes()).map_err(|problem| problem.to_string())?;
    }
    Ok(())
}

fn changed(starter: &str, changes: &str) -> Result<String, String> {
    let mut text = format!("\n{}", starter.replace("\r\n", "\n"));
    let lines: Vec<&str> = changes.lines().collect();
    for part in lines.split(|line| line.starts_with(NEXT)).filter(|part| !part.is_empty()) {
        let without = |sign: char| -> String {
            let kept = part.iter().filter(|line| !line.starts_with(sign));
            kept.map(|line| format!("\n{}", line.get(1..).unwrap_or_default())).collect::<String>() + "\n"
        };
        let (old, new) = (without('+'), without('-'));
        let places = text.matches(&old).count();
        if places != 1 {
            return Err(format!("{places} places look like this:{old}"));
        }
        text = text.replacen(&old, &new, 1);
    }
    Ok(text.split_off(1))
}

#[cfg(test)]
mod tests {
    use super::*;

    const STARTER: &str = "fn a() {\n    todo!()\n}\n\nfn b() {\n    todo!()\n}\n";

    #[test]
    fn changes_go_to_their_place() {
        let changes = " fn a() {\n-    todo!()\n+    1;\n@@ b\n fn b() {\n-    todo!()\n }";
        assert_eq!(changed(STARTER, changes).unwrap(), "fn a() {\n    1;\n}\n\nfn b() {\n}\n");
    }

    #[test]
    fn a_new_file_is_only_new_lines() {
        assert_eq!(changed("", "+one\n+two").unwrap(), "one\ntwo\n");
    }

    #[test]
    fn a_change_needs_exactly_one_place() {
        for changes in ["-    todo!()\n+    1", "-    gone()\n+    1", "+new"] {
            assert!(changed(STARTER, changes).is_err(), "{changes}");
        }
    }
}
