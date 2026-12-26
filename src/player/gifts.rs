use super::Save;
use super::rewards::MOST_TORCHES;
use crate::dice;
use crate::world::{Quest, World};

const CHANCE: u64 = 12;
const XP_STEPS: [u32; 3] = [15, 25, 40];

#[derive(Clone, Debug, PartialEq)]
pub enum Gift {
    Xp(u32),
    Torch,
    Hat(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Chest {
    pub gift: Gift,
    pub fact: Option<(String, String)>,
}

impl Gift {
    pub fn name(&self) -> String {
        match self {
            Gift::Xp(xp) => format!("{xp} XP"),
            Gift::Torch => "a torch".into(),
            Gift::Hat(hat) => format!("a hat ({hat})"),
        }
    }
}

impl Save {
    pub fn open_chest(&mut self, world: &World, quest: &Quest) -> Option<Chest> {
        let seed = |what: &str| dice::hash(format!("{what} {} {}", quest.id, self.done.len()).as_bytes());
        if seed("chance") % 100 >= u64::from(self.luck) * CHANCE {
            self.luck += 1;
            return None;
        }
        let pick = |what: &str, count: usize| (seed(what) % count.max(1) as u64) as usize;
        let hats: Vec<&String> = world.words("Chest hats").iter().filter(|hat| !self.hats.contains(*hat)).collect();
        let open: Vec<&(String, String)> =
            world.facts.iter().filter(|(fact, _)| !self.facts.contains(&key(fact))).collect();
        let fact = open.get(pick("fact", open.len())).map(|fact| (*fact).clone());
        let gift = match pick("gift", 5) {
            0 | 1 if !hats.is_empty() => Gift::Hat(hats[pick("hat", hats.len())].clone()),
            2 if self.torches < MOST_TORCHES => Gift::Torch,
            _ => Gift::Xp(XP_STEPS[pick("xp", XP_STEPS.len())]),
        };
        match &gift {
            Gift::Xp(xp) => self.xp += xp,
            Gift::Torch => _ = self.earn_torch(),
            Gift::Hat(hat) => _ = self.hats.insert(hat.clone()),
        }
        self.facts.extend(fact.iter().map(|(fact, _)| key(fact)));
        self.luck = 0;
        Some(Chest { gift, fact })
    }
}

fn key(fact: &str) -> String {
    format!("{:x}", dice::hash(fact.as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chests_come_as_a_surprise_but_always_again() {
        let world = crate::world::open().unwrap();
        let mut save = Save::default();
        let mut waits = Vec::new();
        let mut since = 0;
        for quest in world.quests().filter(|quest| !quest.boss) {
            save.done.insert(quest.id.clone());
            since += 1;
            if let Some(chest) = save.open_chest(world, quest) {
                assert!(chest.fact.is_some(), "no fact is left after {} chests", waits.len());
                waits.push(since);
                since = 0;
            }
        }
        waits.sort_unstable();
        assert!(waits.len() > 40 && waits.last().is_some_and(|longest| *longest < 10), "{waits:?}");
        assert!(waits.first() != waits.last() && save.hats.len() > 5);
    }

    #[test]
    fn the_first_win_has_no_chest() {
        let world = crate::world::open().unwrap();
        assert!(Save::default().open_chest(world, world.quests().next().unwrap()).is_none());
    }
}
