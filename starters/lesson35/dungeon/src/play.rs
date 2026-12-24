use crate::game::Game;
use crate::map::Place;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Command {
    Walk(Place),
    Drink,
    Wait,
    Leave,
}

#[derive(Debug, PartialEq)]
pub enum Ending {
    Won { gold: u32 },
    Dead { depth: u32 },
    Left,
}

pub fn command(word: &str) -> Option<Command> {
    todo!()
}

pub fn play(seed: u64, mut next: impl FnMut(&Game) -> Command) -> Ending {
    todo!()
}
