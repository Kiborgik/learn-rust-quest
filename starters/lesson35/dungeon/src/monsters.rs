use crate::game::Game;
use crate::map::Place;

pub const HIT: i32 = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Rat,
    Orc,
    Dragon,
}

pub struct Stats {
    pub sign: char,
    pub name: &'static str,
    pub hp: i32,
    pub bite: i32,
}

impl Kind {
    pub const ALL: [Kind; 3] = [Kind::Rat, Kind::Orc, Kind::Dragon];

    pub fn stats(self) -> Stats {
        match self {
            Kind::Rat => Stats { sign: 'r', name: "rat", hp: 3, bite: 1 },
            Kind::Orc => Stats { sign: 'o', name: "orc", hp: 8, bite: 2 },
            Kind::Dragon => Stats { sign: 'D', name: "dragon", hp: 24, bite: 4 },
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Monster {
    pub kind: Kind,
    pub place: Place,
    pub hp: i32,
}

impl Monster {
    pub fn new(kind: Kind, place: Place) -> Monster {
        Monster { kind, place, hp: kind.stats().hp }
    }
}

pub fn fight(game: &mut Game, index: usize) {
    todo!()
}

pub fn monsters_turn(game: &mut Game) {
    todo!()
}
