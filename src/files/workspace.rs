use super::checks::without_code;
use super::starters::{EDITION, Piece, pieces};
use super::versions::{Versions, content_hash};
use super::{BACKUP, exercises, home};
use crate::world::{Quest, World, without_number};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use std::{fs, io};

const GENERATED: &[&str] = &["target", "Cargo.lock", "proptest-regressions"];
const GENERATED_ENDINGS: &[&str] = &[".pending-snap", ".snap.new"];
const EDITOR_MANIFEST: &str = r#"[package]
name = "rust-quest-exercises"
version = "0.0.0"
edition = "{EDITION}"
publish = false
autobins = false
autoexamples = false
autotests = false
autobenches = false

[lints.rust]
dead_code = "allow"

[workspace]
resolver = "3"
"#;

pub struct Synced<'a> {
    pub created: usize,
    pub updated: Vec<&'a Quest>,
}

pub fn sync(world: &World) -> io::Result<Synced<'_>> {
    let mut versions = Versions::load();
    follow_quests(world, &mut versions)?;
    let mut synced = Synced { created: 0, updated: vec![] };
    let mut in_use = BTreeSet::new();
    for quest in world.quests() {
        for piece in pieces(world, quest)? {
            let target = exercises().join(&piece.path);
            let starter = content_hash(&piece.data);
            in_use.insert(piece.path.clone());
            let Some(current) = read_if_there(&target)? else {
                write(&target, &piece.data)?;
                versions.set(&piece.path, starter);
                synced.created += 1;
                continue;
            };
            let now = content_hash(&current);
            if now != starter {
                if !versions.is_untouched(&piece.path, now) {
                    continue;
                }
                write(&target, &piece.data)?;
                if !piece.path.ends_with(".md") && synced.updated.last().is_none_or(|q| q.id != quest.id) {
                    synced.updated.push(quest);
                }
            }
            versions.set(&piece.path, starter);
        }
    }
    clear_out(&in_use, &mut versions)?;
    versions.save()?;
    write_if_changed(&exercises().join("Cargo.toml"), &editor_manifest(world))?;
    Ok(synced)
}

fn follow_quests(world: &World, versions: &mut Versions) -> io::Result<()> {
    let known = versions.paths();
    for quest in world.quests().filter(|quest| quest.package.is_none()) {
        let target = exercises().join(&quest.open);
        if target.exists() {
            continue;
        }
        let same_quest = |path: &&String| without_number(path) == without_number(&quest.open);
        let Some(old) = known.iter().filter(same_quest).find(|path| exercises().join(path).is_file()) else { continue };
        let source = exercises().join(old);
        versions.follow(old, &quest.open, content_hash(&read(&source)?));
        fs::rename(&source, &target).map_err(|e| named(&source, &e))?;
    }
    Ok(())
}

fn clear_out(in_use: &BTreeSet<String>, versions: &mut Versions) -> io::Result<()> {
    for path in versions.paths().difference(in_use) {
        let target = exercises().join(path);
        if let Some(current) = read_if_there(&target)?
            && versions.is_untouched(path, content_hash(&current))
        {
            fs::remove_file(&target)?;
            target.ancestors().skip(1).take_while(|folder| fs::remove_dir(folder).is_ok()).for_each(drop);
            versions.forget(path);
        }
    }
    Ok(())
}

pub fn has_update(world: &World, quest: &Quest) -> bool {
    let versions = Versions::load();
    pieces(world, quest).unwrap_or_default().iter().any(|piece| {
        let Ok(current) = fs::read(exercises().join(&piece.path)) else { return false };
        let starter = content_hash(&piece.data);
        content_hash(&current) != starter && versions.is_outdated(&piece.path, starter)
    })
}

pub fn restore(world: &World, quest: &Quest) -> io::Result<usize> {
    let mut wanted = pieces(world, quest)?;
    if quest.is_staged() {
        wanted.retain(|piece| piece.path == quest.open);
        return put_back(&wanted, &BTreeSet::new());
    }
    put_back(&wanted, &player_files(quest)?)
}

pub fn restore_all(world: &World) -> io::Result<usize> {
    let (mut wanted, mut present) = (Vec::new(), BTreeSet::new());
    for quest in world.quests() {
        wanted.extend(pieces(world, quest)?);
        present.extend(player_files(quest)?);
    }
    put_back(&wanted, &present)
}

fn put_back(wanted: &[Piece], present: &BTreeSet<String>) -> io::Result<usize> {
    let mut versions = Versions::load();
    let mut changed = 0;
    for piece in wanted {
        versions.set(&piece.path, content_hash(&piece.data));
        let target = exercises().join(&piece.path);
        match read_if_there(&target)? {
            Some(current) if current == piece.data => continue,
            Some(current) => write(&backup_of(&piece.path), &current)?,
            None => {}
        }
        write(&target, &piece.data)?;
        changed += 1;
    }
    let in_use: BTreeSet<&String> = wanted.iter().map(|piece| &piece.path).collect();
    for path in present.iter().filter(|path| !in_use.contains(path)) {
        let extra = exercises().join(path);
        write(&backup_of(path), &read(&extra)?)?;
        fs::remove_file(&extra)?;
        changed += 1;
    }
    versions.save()?;
    Ok(changed)
}

pub fn newest_change(quest: &Quest) -> Option<(SystemTime, usize)> {
    let files = player_files(quest).ok()?;
    let times = files.iter().filter_map(|f| fs::metadata(exercises().join(f)).ok()?.modified().ok());
    Some((times.max()?, files.len()))
}

fn player_files(quest: &Quest) -> io::Result<BTreeSet<String>> {
    let Some(folder) = &quest.package else {
        return Ok(BTreeSet::from([quest.open.clone()]));
    };
    let files = files_under(&exercises().join(folder))?;
    Ok(files.into_iter().map(|f| format!("{folder}/{f}")).collect())
}

pub fn snapshot(quest: &Quest) -> Vec<(String, String)> {
    let is_code = |path: &String| !path.contains("/tests/") && !path.ends_with(".md");
    let paths = player_files(quest).unwrap_or_default().into_iter().filter(is_code);
    paths.filter_map(|path| Some((path.clone(), fs::read_to_string(exercises().join(path)).ok()?))).collect()
}

pub fn empty(world: &World, quest: &Quest) -> io::Result<()> {
    let open = pieces(world, quest)?.into_iter().find(|piece| piece.path == quest.open);
    let text = open.map(|piece| String::from_utf8_lossy(&piece.data).into_owned()).unwrap_or_default();
    put(&[(quest.open.clone(), without_code(&text))])
}

pub fn put(files: &[(String, String)]) -> io::Result<()> {
    for (path, text) in files {
        let target = exercises().join(path);
        if let Some(current) = read_if_there(&target)?.filter(|current| current != text.as_bytes()) {
            write(&backup_of(path), &current)?;
        }
        write(&target, text.as_bytes())?;
    }
    Ok(())
}

fn editor_manifest(world: &World) -> String {
    let packages: BTreeSet<&String> = world.quests().filter_map(|q| q.package.as_ref()).collect();
    let mut text = EDITOR_MANIFEST.replace("{EDITION}", EDITION);
    text += "members = [\n";
    for folder in packages {
        text += &format!("    \"{folder}\",\n");
    }
    text += "]\n";
    for quest in world.quests().filter(|q| q.package.is_none()) {
        text += &format!("\n[[bin]]\nname = \"{}\"\npath = \"{}\"\n", quest.id, quest.open);
    }
    text
}

pub fn files_under(folder: &Path) -> io::Result<Vec<String>> {
    let mut found = Vec::new();
    let mut open = vec![String::new()];
    while let Some(inside) = open.pop() {
        let entries = match fs::read_dir(folder.join(&inside)) {
            Ok(entries) => entries,
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e),
        };
        for entry in entries {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().into_owned();
            if is_generated(&name) {
                continue;
            }
            let path = if inside.is_empty() { name } else { format!("{inside}/{name}") };
            if entry.file_type()?.is_dir() { &mut open } else { &mut found }.push(path);
        }
    }
    found.sort();
    Ok(found)
}

fn is_generated(name: &str) -> bool {
    GENERATED.contains(&name) || GENERATED_ENDINGS.iter().any(|end| name.ends_with(end))
}

fn backup_of(path: &str) -> PathBuf {
    home().join(BACKUP).join("exercises").join(path)
}

pub fn read(path: &Path) -> io::Result<Vec<u8>> {
    fs::read(path).map_err(|e| named(path, &e))
}

fn read_if_there(path: &Path) -> io::Result<Option<Vec<u8>>> {
    match fs::read(path) {
        Ok(data) => Ok(Some(data)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(named(path, &e)),
    }
}

pub fn write(path: &Path, data: &[u8]) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    fs::write(path, data).map_err(|e| named(path, &e))
}

fn write_if_changed(path: &Path, text: &str) -> io::Result<()> {
    if fs::read_to_string(path).is_ok_and(|now| now == text) { Ok(()) } else { write(path, text.as_bytes()) }
}

fn named(path: &Path, error: &io::Error) -> io::Error {
    io::Error::new(error.kind(), format!("{}: {error}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::empty_home;
    use crate::world;

    const HELLO: &str = "lesson01/01_hello.rs";
    const VARIABLES: &str = "lesson01/02_variables.rs";
    const UNOPENED: &str = "lesson35/dungeon/src/main.rs";

    fn put(path: &str, text: &str) {
        write(&exercises().join(path), text.as_bytes()).unwrap();
    }

    fn text(path: &str) -> Option<String> {
        fs::read_to_string(exercises().join(path)).ok()
    }

    fn quest(world: &'static World, path: &str) -> &'static Quest {
        world.quests().find(|quest| quest.open == path).unwrap()
    }

    #[test]
    fn an_update_touches_only_untouched_files() {
        empty_home();
        let world = world::small();
        sync(world).unwrap();
        let mut versions = Versions::load();
        let files =
            [(HELLO, "old"), (VARIABLES, "mine"), ("lesson01/gone/a.rs", "old"), ("lesson01/kept/a.rs", "mine")];
        for (path, now) in files {
            put(path, now);
            versions.set(path, content_hash(b"old"));
        }
        versions.save().unwrap();

        let updated: Vec<&str> = sync(world).unwrap().updated.iter().map(|quest| quest.open.as_str()).collect();
        assert_eq!(updated, [HELLO]);
        assert_ne!(text(HELLO).unwrap(), "old");
        assert_eq!(text(VARIABLES).unwrap(), "mine");
        assert_eq!(text("lesson01/kept/a.rs").unwrap(), "mine");
        assert!(!exercises().join("lesson01/gone").exists());
        assert!(has_update(world, quest(world, VARIABLES)) && !has_update(world, quest(world, HELLO)));
    }

    #[test]
    fn a_file_follows_its_quest_to_the_new_number() {
        empty_home();
        let world = world::small();
        let mut versions = Versions::default();
        let old_places = [("lesson01/77_hello.rs", "mine"), ("lesson01/78_variables.rs", "old")];
        for (path, now) in old_places {
            put(path, now);
            versions.set(path, content_hash(b"old"));
        }
        versions.save().unwrap();

        sync(world).unwrap();
        assert_eq!(text(HELLO).as_deref(), Some("mine"));
        assert!(has_update(world, quest(world, HELLO)));
        assert_ne!(text(VARIABLES).as_deref(), Some("old"));
        assert!(old_places.iter().all(|(path, _)| text(path).is_none()));
    }

    #[test]
    fn restore_backs_up_what_it_replaces() {
        empty_home();
        let world = world::small();
        sync(world).unwrap();
        let starter = text(HELLO);
        put(HELLO, "mine");
        assert_eq!(restore(world, quest(world, HELLO)).unwrap(), 1);
        assert_eq!(text(HELLO), starter);
        assert_eq!(fs::read_to_string(backup_of(HELLO)).unwrap(), "mine");
        assert_eq!(restore(world, quest(world, HELLO)).unwrap(), 0);
    }

    #[test]
    fn restore_in_a_shared_project_changes_one_file() {
        empty_home();
        let world = world::small();
        sync(world).unwrap();
        let (own, other) = ("lesson35/dungeon/src/game.rs", "lesson35/dungeon/src/map.rs");
        let starter = text(own);
        put(own, "mine");
        put(other, "mine");
        assert_eq!(restore(world, quest(world, own)).unwrap(), 1);
        assert_eq!((text(own), text(other).as_deref()), (starter, Some("mine")));
    }

    #[test]
    fn a_full_reset_reaches_every_file() {
        empty_home();
        let world = world::small();
        sync(world).unwrap();
        let (starter, extra) = (text(UNOPENED), UNOPENED.replace("main", "bow"));
        put(UNOPENED, "mine");
        put(&extra, "mine");
        assert_eq!(restore_all(world).unwrap(), 2);
        assert_eq!(text(UNOPENED), starter);
        assert!(text(&extra).is_none() && backup_of(&extra).is_file());
    }
}
