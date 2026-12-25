mod blocks;
mod brief;
mod fight;
mod load;
#[cfg(test)]
mod tests;

pub use blocks::{Block, blocks};
pub use brief::{Brief, Settings, without_spoilers};
pub use fight::{Fight, FightKind};
pub use load::without_number;

use std::collections::BTreeMap;
use std::sync::OnceLock;

pub struct World {
    pub acts: Vec<Act>,
    pub crates: BTreeMap<String, String>,
    pub beasts: Vec<Beast>,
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

impl World {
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

    pub fn region_after(&self, region: &Region) -> Option<&Region> {
        self.regions().skip_while(|r| r.number != region.number).nth(1)
    }

    pub fn is_hidden(&self, region: &Region) -> bool {
        self.regions().skip_while(|r| r.number != region.number).any(|r| r.number < region.number)
    }

    pub fn beast(&self, code: &str) -> Option<&Beast> {
        self.beasts.iter().find(|b| b.code == code)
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
    pub fn stage_names(&self) -> impl DoubleEndedIterator<Item = String> {
        (1..=self.brief.settings.stage.unwrap_or(0)).map(|stage| format!("stage_{stage}"))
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
