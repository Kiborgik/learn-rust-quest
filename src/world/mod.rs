mod art;
mod blocks;
mod brief;
mod fight;
mod load;
mod sheet;
#[cfg(test)]
mod tests;

pub use art::{Art, Drawing, Face, Land, width};
pub use blocks::{Block, blocks};
pub use brief::{Brief, Goal, Settings, without_spoilers};
pub use fight::{Fight, FightKind};
pub use load::{OWN_FOLDER, own_world, without_number};
pub use sheet::hex;

use crate::date::Date;
use std::collections::BTreeMap;
use std::sync::OnceLock;

pub const STAGE: &str = "stage_";
const STRANGER: &str = "other";
const UNREADABLE: &str = "syntax";

pub struct World {
    pub acts: Vec<Act>,
    pub crates: BTreeMap<String, String>,
    pub beasts: Vec<Beast>,
    pub signs: Vec<(String, String)>,
    pub words: BTreeMap<String, Vec<String>>,
    pub films: BTreeMap<String, Vec<String>>,
    pub tunes: BTreeMap<String, String>,
    pub editors: Vec<(String, String)>,
    pub facts: Vec<(String, String)>,
    pub tricks: Vec<Trick>,
    pub figures: BTreeMap<String, (String, Drawing)>,
    pub voices: BTreeMap<String, Vec<String>>,
    pub chronicle: BTreeMap<String, Vec<String>>,
    pub points: BTreeMap<String, [u32; 4]>,
    pub classes: Vec<Class>,
    pub seasons: Vec<Season>,
    pub secrets: Vec<Secret>,
    pub samples: BTreeMap<String, Sample>,
    pub art: Art,
}

pub struct Sample {
    pub file: String,
    pub items: Vec<String>,
    pub about: String,
    pub change: Option<(String, String)>,
    pub then: String,
}

pub struct Trick {
    pub from: String,
    pub to: String,
    pub about: String,
}

pub struct Season {
    pub from: (u32, u32),
    pub to: (u32, u32),
    pub name: String,
    pub falls: String,
    pub hat: String,
    pub words: String,
}

pub struct Secret {
    pub word: String,
    pub answer: String,
    pub trophy: String,
}

pub struct Class {
    pub stats: [String; 2],
    pub name: String,
    pub about: String,
}

pub struct Act {
    pub title: String,
    pub regions: Vec<Region>,
}

pub struct Region {
    pub number: u32,
    pub folder: String,
    pub name: String,
    pub topic: String,
    pub trophy: Trophy,
    pub land: String,
    pub quests: Vec<Quest>,
}

pub struct Trophy {
    pub id: String,
    pub name: String,
}

pub struct Quest {
    pub id: String,
    pub region: u32,
    pub code: String,
    pub boss: bool,
    pub xp: u32,
    pub stem: String,
    pub package: Option<String>,
    pub open: String,
    pub brief: Brief,
}

pub struct Beast {
    pub code: String,
    pub name: String,
    pub meaning: String,
    pub remedy: String,
    pub face: Face,
}

pub enum Spot<'a> {
    Quest(&'a Quest),
    Region(&'a Region),
}

static WORLD: OnceLock<World> = OnceLock::new();

pub fn open() -> Result<&'static World, String> {
    if WORLD.get().is_none() {
        let _ = WORLD.set(World::load(&crate::files::starters())?);
    }
    Ok(WORLD.get().expect("the world was just set"))
}

#[cfg(test)]
pub fn part(keep: impl Fn(&Quest) -> bool) -> &'static World {
    changed(keep, |_| ())
}

#[cfg(test)]
pub fn changed(keep: impl Fn(&Quest) -> bool, change: impl Fn(&mut Quest)) -> &'static World {
    let mut world = World::load(&crate::files::starters()).unwrap();
    for act in &mut world.acts {
        act.regions.iter_mut().for_each(|region| region.quests.retain(&keep));
        act.regions.retain(|region| !region.quests.is_empty());
        act.regions.iter_mut().flat_map(|region| &mut region.quests).for_each(&change);
    }
    world.acts.retain(|act| !act.regions.is_empty());
    Box::leak(Box::new(world))
}

#[cfg(test)]
pub fn small() -> &'static World {
    part(|quest| [1, 35].contains(&quest.region))
}

impl World {
    pub fn season(&self, date: Date) -> Option<&Season> {
        let today = (date.month, date.day);
        self.seasons.iter().find(|season| match season.from <= season.to {
            true => (season.from..=season.to).contains(&today),
            false => today >= season.from || today <= season.to,
        })
    }

    pub fn regions(&self) -> impl Iterator<Item = &Region> {
        self.acts.iter().flat_map(|a| &a.regions)
    }

    pub fn quests(&self) -> impl Iterator<Item = &Quest> {
        self.regions().flat_map(|r| &r.quests)
    }

    pub fn region(&self, number: u32) -> Option<&Region> {
        self.regions().find(|r| r.number == number)
    }

    pub fn region_of(&self, quest: &Quest) -> &Region {
        self.region(quest.region).expect("every quest belongs to a region")
    }

    pub fn act_of(&self, region: &Region) -> &Act {
        self.acts
            .iter()
            .find(|a| a.regions.iter().any(|r| r.number == region.number))
            .expect("every region belongs to an act")
    }

    pub fn quest(&self, id: &str) -> Option<&Quest> {
        self.quests().find(|q| q.id == id)
    }

    pub fn moved(&self, id: &str) -> Option<&Quest> {
        let name = without_number(id)?;
        self.quests().find(|q| q.id != id && without_number(&q.id) == Some(name))
    }

    pub fn is_hidden(&self, region: &Region) -> bool {
        self.regions().skip_while(|r| r.number != region.number).any(|r| r.number < region.number)
    }

    pub fn beast(&self, code: &str) -> Option<&Beast> {
        self.beasts.iter().find(|b| b.code == code)
    }

    pub fn monster(&self, code: &str) -> &Beast {
        self.beast(code).or_else(|| self.beast(STRANGER)).expect("the bestiary has a card for strangers")
    }

    pub fn words(&self, kind: &str) -> &[String] {
        self.words.get(kind).map_or(&[], Vec::as_slice)
    }

    pub fn say(&self, kind: &str, turn: usize) -> &str {
        let lines = self.words(kind);
        lines.get(turn % lines.len().max(1)).map_or("", String::as_str)
    }

    pub fn code_for(&self, message: &str) -> &str {
        self.signs.iter().find(|(words, _)| message.contains(words)).map_or(UNREADABLE, |(_, code)| code)
    }

    pub fn find(&self, text: &str) -> Option<Spot<'_>> {
        let wanted = text.trim().to_lowercase();
        if wanted.is_empty() {
            return None;
        }
        if let Ok(number) = wanted.parse() {
            return self.region(number).map(Spot::Region);
        }
        if let Some(quest) = self.quests().find(|q| q.answers_to(&wanted)) {
            return Some(Spot::Quest(quest));
        }
        let has = |s: &str| s.to_lowercase().contains(&wanted);
        self.regions()
            .find(|r| has(&r.name) || has(&r.topic))
            .map(Spot::Region)
            .or_else(|| self.quests().find(|q| has(&q.brief.title)).map(Spot::Quest))
    }
}

impl Region {
    pub fn boss(&self) -> Option<&Quest> {
        self.quests.iter().find(|q| q.boss)
    }

    pub fn notes(&self) -> String {
        format!("{}/README.md", self.folder)
    }
}

impl Quest {
    pub fn crate_name(&self) -> &str {
        self.brief.settings.package.as_ref().unwrap_or(&self.id)
    }

    pub fn stage_names(&self) -> impl DoubleEndedIterator<Item = String> {
        (1..=self.brief.settings.stage.unwrap_or(0)).map(|stage| format!("{STAGE}{stage}"))
    }

    pub fn is_own(&self) -> bool {
        self.region == load::OWN_REGION
    }

    pub fn is_staged(&self) -> bool {
        self.brief.settings.stage.is_some()
    }

    pub fn fight(&self) -> Option<Fight> {
        self.boss.then(|| self.brief.settings.fight.clone().unwrap_or_default())
    }

    pub fn answers_to(&self, wanted: &str) -> bool {
        let numbered = format!("{}-{}", self.region, self.step());
        [self.id.to_lowercase(), self.code.to_lowercase(), numbered].iter().any(|n| n == wanted)
    }

    fn step(&self) -> &str {
        load::step(self.stem.rsplit('/').next().unwrap_or_default())
    }
}
