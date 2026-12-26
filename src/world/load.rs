use super::blocks::blocks;
use super::sheet::{Part, parts};
use super::{
    Act, Art, Beast, Block, Brief, Class, Drawing, Quest, Region, Sample, Season, Secret, Trick, Trophy, World,
};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

pub const MAP: &str = "world.md";
pub const CRATES: &str = "crates.toml";
pub const BESTIARY: &str = "bestiary.md";
const ART: &str = "art.md";
const SIGNS: &str = "Words";
const WORDS: &str = "words.md";
const FILMS: &str = "films.md";
const TUNES: &str = "tunes.md";
const EDITORS: &str = "editors.md";
const FACTS: &str = "facts.md";
const GREMLIN: &str = "gremlin.md";
const SKY: &str = "sky.md";
const VOICES: &str = "voices.md";
const CHRONICLE: &str = "chronicle.md";
const CLASSES: &str = "classes.md";
const SEASONS: &str = "seasons.md";
const SECRETS: &str = "secrets.md";
const CODE: &str = "code.md";
const NOTES: &str = "README.md";
const FOLDER: &str = "lesson";
const BOSS: &str = "boss";
pub const OWN_REGION: u32 = 0;
pub const OWN_FOLDER: &str = "my-quests";

impl World {
    pub fn load(root: &Path) -> Result<World, String> {
        Ok(World {
            acts: acts(root)?,
            crates: crates(root)?,
            beasts: beasts(root)?,
            signs: signs(root)?,
            words: words(root, WORDS)?,
            films: words(root, FILMS)?,
            tunes: pairs(root, TUNES)?.into_iter().collect(),
            editors: pairs(root, EDITORS)?,
            facts: pairs(root, FACTS)?,
            tricks: tricks(root)?,
            figures: figures(root)?,
            voices: words(root, VOICES)?,
            chronicle: words(root, CHRONICLE)?,
            points: rows(root, CLASSES, "Points")?.iter().map(|row| points(row)).collect::<Result<_, _>>()?,
            seasons: table(root, SEASONS)?.into_iter().map(season).collect::<Result<_, _>>()?,
            secrets: table(root, SECRETS)?.into_iter().map(secret).collect::<Result<_, _>>()?,
            classes: rows(root, CLASSES, "Names")?.into_iter().map(class).collect::<Result<_, _>>()?,
            samples: table(root, CODE)?.into_iter().map(sample).collect::<Result<_, _>>()?,
            art: Art::read(&read(&root.join(ART))?).map_err(|e| format!("{ART}: {e}"))?,
        })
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
    let [name, folder, topic, xp, boss_xp, trophy, trophy_id, land] = row else {
        return Err(format!("{MAP}: a region row needs 8 cells: {}", row.join(" | ")));
    };
    let number = |text: &str| text.parse::<u32>().map_err(|_| format!("{MAP}: {name}: bad number {text}"));
    let mut region = Region {
        number: number(folder.trim_prefix(FOLDER))?,
        folder: folder.clone(),
        name: name.clone(),
        topic: topic.clone(),
        trophy: Trophy { id: trophy_id.clone(), name: trophy.clone() },
        land: land.clone(),
        quests: vec![],
    };
    let (xp, boss_xp) = (number(xp)?, number(boss_xp)?);
    for stem in briefs(&root.join(folder))? {
        let boss = stem.ends_with(BOSS);
        region.quests.push(quest(root, &region, &stem, boss, if boss { boss_xp } else { xp })?);
    }
    Ok(region)
}

pub fn own_world(home: &Path) -> Result<World, String> {
    let mut region = Region {
        number: OWN_REGION,
        folder: OWN_FOLDER.into(),
        name: "My Quests".into(),
        topic: "quests from you and your friends".into(),
        trophy: Trophy { id: "own".into(), name: "Quest Maker".into() },
        land: "meadow".into(),
        quests: vec![],
    };
    for name in briefs(&home.join(OWN_FOLDER)).unwrap_or_default() {
        let own = quest(home, &region, &name, false, 0)?;
        region.quests.push(Quest { code: name, ..own });
    }
    let act = Act { title: "Your own quests".into(), regions: vec![region] };
    Ok(World { acts: vec![act], ..World::load(&crate::files::starters())? })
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
    parts(&read(&root.join(BESTIARY))?)
        .iter()
        .filter(|part| part.chapter != SIGNS)
        .flat_map(Part::rows)
        .map(beast)
        .collect()
}

fn table(root: &Path, file: &str) -> Result<Vec<Vec<String>>, String> {
    Ok(parts(&read(&root.join(file))?).iter().flat_map(Part::rows).map(<[String]>::to_vec).collect())
}

fn season(row: Vec<String>) -> Result<Season, String> {
    let wrong = format!("{SEASONS}: two dates, a name, signs, a hat and words: {}", row.join(" | "));
    let date =
        |text: &str| text.split_once('-').and_then(|(month, day)| Some((month.parse().ok()?, day.parse().ok()?)));
    let [from, to, name, falls, hat, words] = row.try_into().map_err(|_| wrong.clone())?;
    let (from, to) = date(&from).zip(date(&to)).ok_or(wrong)?;
    Ok(Season { from, to, name, falls, hat, words })
}

fn sample(row: Vec<String>) -> Result<(String, Sample), String> {
    let wrong = |row: Vec<String>| format!("{CODE}: a row needs 7 cells: {}", row.join(" | "));
    let [folder, file, items, about, new, old, then] = row.try_into().map_err(wrong)?;
    let items = items.split(", ").map(String::from).collect();
    let [new, old] = [new, old].map(|code| code.trim_matches('`').to_string());
    let change = (!old.is_empty()).then_some((new, old));
    Ok((folder, Sample { file, items, about, change, then }))
}

fn secret(row: Vec<String>) -> Result<Secret, String> {
    let wrong = |row: Vec<String>| format!("{SECRETS}: a word, an answer and a trophy: {}", row.join(" | "));
    let [word, answer, trophy] = row.try_into().map_err(wrong)?;
    Ok(Secret { word, answer, trophy })
}

fn rows(root: &Path, file: &str, chapter: &str) -> Result<Vec<Vec<String>>, String> {
    let parts = parts(&read(&root.join(file))?);
    Ok(parts.iter().filter(|part| part.chapter == chapter).flat_map(Part::rows).map(<[String]>::to_vec).collect())
}

fn figures(root: &Path) -> Result<BTreeMap<String, (String, Drawing)>, String> {
    let figure = |part: &Part| {
        let (folder, name) = part
            .chapter
            .split_once(": ")
            .ok_or_else(|| format!("{SKY}: a title is a folder and a name: {}", part.chapter))?;
        let drawing = part.codes().next().ok_or_else(|| format!("{SKY}: {name} has no drawing"))?;
        Ok((folder.to_string(), (name.to_string(), drawing.lines().map(String::from).collect())))
    };
    parts(&read(&root.join(SKY))?).iter().skip(1).map(figure).collect()
}

fn tricks(root: &Path) -> Result<Vec<Trick>, String> {
    let code = |cell: &str| cell.strip_prefix('`').and_then(|cell| cell.strip_suffix('`')).map(String::from);
    let trick = |row: &[String]| {
        let [from, to, about] = row else { return None };
        Some(Trick { from: code(from).filter(|from| !from.is_empty())?, to: code(to)?, about: about.clone() })
    };
    let parts = parts(&read(&root.join(GREMLIN))?);
    let wrong = |row: &[String]| format!("{GREMLIN}: two signs in `` and a sentence: {}", row.join(" | "));
    parts.iter().flat_map(Part::rows).map(|row| trick(row).ok_or_else(|| wrong(row))).collect()
}

fn points(row: &[String]) -> Result<(String, [u32; 4]), String> {
    let numbers: Option<Vec<u32>> = row[1..].iter().map(|cell| cell.parse().ok()).collect();
    let numbers = numbers.and_then(|numbers| numbers.try_into().ok());
    Ok((row[0].clone(), numbers.ok_or_else(|| format!("{CLASSES}: {} needs 4 numbers", row[0]))?))
}

fn class(row: Vec<String>) -> Result<Class, String> {
    let wrong = |row: Vec<String>| format!("{CLASSES}: a class has 4 cells: {}", row.join(" | "));
    let [first, second, name, about] = row.try_into().map_err(wrong)?;
    Ok(Class { stats: [first, second], name, about })
}

fn pairs(root: &Path, file: &str) -> Result<Vec<(String, String)>, String> {
    let pair = |row: &[String]| (row[0].clone(), row[1..].join(" "));
    Ok(parts(&read(&root.join(file))?).iter().flat_map(Part::rows).map(pair).collect())
}

fn words(root: &Path, file: &str) -> Result<BTreeMap<String, Vec<String>>, String> {
    let line = |block: &Block| if let Block::Item { text, .. } = block { Some(text.clone()) } else { None };
    let lines = |part: &Part| (part.chapter.clone(), part.blocks.iter().filter_map(line).collect());
    let parts = parts(&read(&root.join(file))?);
    Ok(parts.iter().skip(1).map(lines).collect())
}

fn signs(root: &Path) -> Result<Vec<(String, String)>, String> {
    let sign = |row: &[String]| {
        let [words, code] = row else { return Err(format!("{BESTIARY}: {SIGNS}: 2 cells: {}", row.join(" | "))) };
        Ok((words.clone(), code.clone()))
    };
    parts(&read(&root.join(BESTIARY))?)
        .iter()
        .filter(|part| part.chapter == SIGNS)
        .flat_map(Part::rows)
        .map(sign)
        .collect()
}

fn beast(row: &[String]) -> Result<Beast, String> {
    let [code, name, meaning, remedy, face] = row else {
        return Err(format!("{BESTIARY}: a row needs 5 cells: {}", row.join(" | ")));
    };
    Ok(Beast {
        code: code.clone(),
        name: name.clone(),
        meaning: meaning.clone(),
        remedy: remedy.clone(),
        face: face.parse().map_err(|e| format!("{BESTIARY}: {code}: {e}"))?,
    })
}
