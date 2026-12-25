use super::blocks::blocks;
use super::{Act, Beast, Block, Brief, Quest, Region, Trophy, World};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

pub const MAP: &str = "world.md";
pub const CRATES: &str = "crates.toml";
pub const BESTIARY: &str = "bestiary.md";
const NOTES: &str = "README.md";
const FOLDER: &str = "lesson";
const BOSS: &str = "boss";

impl World {
    pub fn load(root: &Path) -> Result<World, String> {
        Ok(World { acts: acts(root)?, crates: crates(root)?, beasts: beasts(root)? })
    }
}

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

fn acts(root: &Path) -> Result<Vec<Act>, String> {
    let mut acts: Vec<Act> = Vec::new();
    for block in blocks(&read(&root.join(MAP))?) {
        match block {
            Block::Heading { level: 2, text } => acts.push(Act { title: text, regions: vec![] }),
            Block::Table(rows) => {
                let act = acts.last_mut().ok_or(format!("{MAP}: a table needs an act heading"))?;
                for row in &rows[1..] {
                    act.regions.push(region(root, row)?);
                }
            }
            _ => {}
        }
    }
    Ok(acts)
}

fn region(root: &Path, row: &[String]) -> Result<Region, String> {
    let [name, folder, topic, xp, boss_xp, trophy, trophy_id] = row else {
        return Err(format!("{MAP}: a region row needs 7 cells: {}", row.join(" | ")));
    };
    let number = |text: &str| text.parse::<u32>().map_err(|_| format!("{MAP}: {name}: bad number {text}"));
    let mut region = Region {
        number: number(folder.trim_prefix(FOLDER))?,
        folder: folder.clone(),
        name: name.clone(),
        topic: topic.clone(),
        trophy: Trophy { id: trophy_id.clone(), name: trophy.clone() },
        quests: vec![],
    };
    let (xp, boss_xp) = (number(xp)?, number(boss_xp)?);
    for stem in briefs(&root.join(folder))? {
        let boss = stem.ends_with(BOSS);
        region.quests.push(quest(root, &region, &stem, boss, if boss { boss_xp } else { xp })?);
    }
    Ok(region)
}

fn briefs(folder: &Path) -> Result<Vec<String>, String> {
    let entries = fs::read_dir(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    let mut stems: Vec<String> = entries
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|name| name != NOTES)
        .filter_map(|name| name.strip_suffix(".md").map(String::from))
        .collect();
    stems.sort();
    Ok(stems)
}

fn quest(root: &Path, region: &Region, name: &str, boss: bool, xp: u32) -> Result<Quest, String> {
    let stem = format!("{}/{name}", region.folder);
    let brief = Brief::parse(&read(&root.join(format!("{stem}.md")))?).map_err(|e| format!("{stem}.md: {e}"))?;
    let folder = brief.settings.package.as_ref().map_or(stem.clone(), |p| format!("{}/{p}", region.folder));
    let package = root.join(&folder).is_dir().then_some(folder);
    let open = match &package {
        Some(folder) => format!("{folder}/{}", brief.settings.open.as_deref().unwrap_or("src/lib.rs")),
        None => format!("{stem}.rs"),
    };
    let number = region.number;
    let step = if boss { BOSS.to_uppercase() } else { step(name).to_string() };
    Ok(Quest {
        id: format!("l{number}_{name}"),
        region: number,
        code: format!("{number}-{step}"),
        boss,
        xp,
        stem,
        package,
        open,
        brief,
    })
}

pub fn step(name: &str) -> &str {
    name.split('_').next().unwrap_or_default().trim_start_matches('0')
}

pub fn without_number(place: &str) -> Option<(&str, &str)> {
    let (region, name) = place.split_once(['/', '_'])?;
    Some((region, name.split_once('_')?.1))
}

fn crates(root: &Path) -> Result<BTreeMap<String, String>, String> {
    Ok(read(&root.join(CRATES))?
        .lines()
        .filter_map(|line| Some((line.split_once(" = ")?.0.to_string(), line.to_string())))
        .collect())
}

fn beasts(root: &Path) -> Result<Vec<Beast>, String> {
    let mut beasts = Vec::new();
    for block in blocks(&read(&root.join(BESTIARY))?) {
        let Block::Table(rows) = block else { continue };
        for row in &rows[1..] {
            let [code, name, meaning, remedy] = &row[..] else {
                return Err(format!("{BESTIARY}: a row needs 4 cells: {}", row.join(" | ")));
            };
            beasts.push(Beast {
                code: code.clone(),
                name: name.clone(),
                meaning: meaning.clone(),
                remedy: remedy.clone(),
            });
        }
    }
    Ok(beasts)
}
