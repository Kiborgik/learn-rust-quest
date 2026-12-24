use crate::map::{Map, Place};
use crate::monsters::Monster;
use crate::things::Thing;

pub const FULL_HP: i32 = 20;

#[derive(Debug, Clone, PartialEq)]
pub struct Hero {
    pub place: Place,
    pub hp: i32,
    pub gold: u32,
    pub potions: u32,
    pub keys: u32,
    pub crown: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Game {
    pub depth: u32,
    pub map: Map,
    pub hero: Hero,
    pub monsters: Vec<Monster>,
    pub things: Vec<(Place, Thing)>,
    pub log: Vec<String>,
}

impl Game {
    pub fn new(map: Map, place: Place) -> Game {
        let hero = Hero { place, hp: FULL_HP, gold: 0, potions: 0, keys: 0, crown: false };
        Game { depth: 1, map, hero, monsters: Vec::new(), things: Vec::new(), log: Vec::new() }
    }

    pub fn say(&mut self, text: impl Into<String>) {
        self.log.push(text.into());
    }

    pub fn walk(&mut self, way: Place) -> bool {
        todo!()
    }
}
