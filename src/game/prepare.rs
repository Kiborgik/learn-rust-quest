use super::Game;
use super::meet::Leave;
use crate::drill;
use crate::player::{CARDS, Event, Oath, What};
use crate::view;
use crate::world::Quest;

const NEMESIS: &str = "⚔ YOUR NEMESIS IS BACK ⚔";
const LETTERS: &str = "abcdefghij";

impl Game {
    pub(super) fn prepare(&mut self, boss: &'static Quest) -> Option<()> {
        if !boss.boss || self.save.done.contains(&boss.id) || self.save.has_packed(boss) {
            return Some(());
        }
        if let Some((code, question)) = drill::nemesis(self.world, &self.save) {
            match self.ask(&question, NEMESIS) {
                Ok(answer) if answer.is_right => self.beat(&code, boss),
                Ok(_) | Err(Leave::Skip) => {}
                Err(Leave::Quit) => return None,
            }
            self.pause()?;
        }
        self.pack(boss)?;
        view::swear(boss);
        let oath = match self.input.line()?.trim() {
            "a" => Some(Oath::NoHint),
            "b" => Some(Oath::FewTries),
            _ => None,
        };
        oath.into_iter().for_each(|oath| self.save.swear(oath, boss));
        self.store();
        Some(())
    }

    fn pack(&mut self, boss: &'static Quest) -> Option<()> {
        let region = self.world.region_of(boss);
        let spells: Vec<&Quest> = region.quests.iter().filter(|quest| !quest.boss).collect();
        let mut cards = self.save.weakest(region);
        if spells.len() > CARDS {
            view::pack(self.world, &self.save, boss);
            let typed = self.input.line()?;
            let place = |sign: char| LETTERS.find(sign.to_ascii_lowercase()).and_then(|place| spells.get(place));
            let mut chosen: Vec<&Quest> = Vec::new();
            for quest in typed.chars().filter_map(place) {
                if !chosen.iter().any(|other| other.id == quest.id) {
                    chosen.push(quest);
                }
            }
            chosen.truncate(CARDS);
            if !chosen.is_empty() {
                cards = chosen;
            }
        }
        self.save.pack(boss, &cards);
        Some(())
    }

    pub(super) fn watch_the_oath(&mut self, boss: &Quest) {
        if self.save.keeps_oath(boss) == Some(false) {
            self.save.oath.clear();
            self.tell(Event::new(What::Broken));
        }
    }

    pub(super) fn oath_bonus(&mut self, boss: &Quest) -> Option<(String, u32)> {
        let is_kept = self.save.keeps_oath(boss) == Some(true);
        if self.save.oath_for(boss).is_some() {
            self.save.oath.clear();
        }
        is_kept.then(|| {
            self.tell(Event::new(What::Kept).with("quest", &boss.brief.title));
            ("oath kept".to_string(), boss.xp)
        })
    }
}
