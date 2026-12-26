use super::Save;
use crate::world::{Class, World};
use std::cmp::Reverse;
use std::fmt::Display;

pub const STATS: [&str; 4] = ["Strength", "Patience", "Memory", "Curiosity"];
const FERRIS: &str = "Ferris";

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum What {
    Start,
    First,
    Better,
    Same,
    Worse,
    Fever,
    Won,
    Again,
    Long,
    Boss,
    Tamed,
    Right,
    Wrong,
    Read,
    Found,
    Rested,
    Ranked,
    Cleared,
    Kept,
    Broken,
    Secret,
}

pub struct Event {
    what: What,
    gaps: Vec<(&'static str, String)>,
}

impl Event {
    pub fn new(what: What) -> Event {
        Event { what, gaps: vec![] }
    }

    pub fn with(mut self, gap: &'static str, word: impl Display) -> Event {
        self.gaps.push((gap, word.to_string()));
        self
    }

    pub fn name(&self) -> String {
        format!("{:?}", self.what).to_lowercase()
    }

    pub fn fill(&self, line: &str) -> String {
        self.gaps.iter().fold(line.to_string(), |line, (gap, word)| line.replace(&format!("{{{gap}}}"), word))
    }
}

impl Save {
    pub fn crab_name(&self) -> &str {
        if self.name.is_empty() { FERRIS } else { &self.name }
    }

    pub fn stats(&self) -> [u32; 4] {
        [self.strength, self.patience, self.memory, self.curiosity]
    }

    pub fn feel(&mut self, points: [u32; 4]) {
        let stats = [&mut self.strength, &mut self.patience, &mut self.memory, &mut self.curiosity];
        stats.into_iter().zip(points).for_each(|(stat, more)| *stat += more);
    }

    pub fn class<'w>(&self, world: &'w World) -> Option<&'w Class> {
        let stats = self.stats();
        let mut order = [0, 1, 2, 3];
        order.sort_by_key(|stat| Reverse(stats[*stat]));
        let is_it = |class: &&Class| class.stats == [STATS[order[0]], STATS[order[1]]];
        world.classes.iter().find(is_it).filter(|_| stats[order[1]] > 0)
    }
}

#[cfg(test)]
mod tests {
    use super::What::*;
    use super::*;
    use crate::world;
    use std::collections::BTreeSet;

    const ALL: [What; 21] = [
        Start, First, Better, Same, Worse, Fever, Won, Again, Long, Boss, Tamed, Right, Wrong, Read, Found, Rested,
        Ranked, Cleared, Kept, Broken, Secret,
    ];

    #[test]
    fn the_texts_only_know_real_events() {
        let world = world::open().unwrap();
        let names: BTreeSet<String> = ALL.iter().map(|what| Event::new(*what).name()).collect();
        let known = world.voices.keys().chain(world.chronicle.keys()).chain(world.points.keys());
        known.for_each(|name| assert!(names.contains(name), "nothing is called {name}"));
        assert!(names.iter().filter(|name| *name != "start").all(|name| world.voices.contains_key(name)));
    }

    #[test]
    fn a_sentence_gets_its_words() {
        let event = Event::new(Boss).with("name", "Olaf").with("tries", 7);
        assert_eq!(event.fill("{name} needed {tries} tries. {name}!"), "Olaf needed 7 tries. Olaf!");
    }

    #[test]
    fn the_two_highest_values_name_the_class() {
        let world = world::open().unwrap();
        let mut save = Save::default();
        assert!(save.class(world).is_none());
        save.feel([1, 5, 0, 3]);
        let class = save.class(world).unwrap();
        assert_eq!(class.stats, ["Patience", "Curiosity"]);
        let pairs: BTreeSet<&[String; 2]> = world.classes.iter().map(|class| &class.stats).collect();
        assert_eq!(pairs.len(), 12);
    }
}
