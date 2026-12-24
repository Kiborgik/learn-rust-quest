use crate::game::Game;
use crate::map::Place;

pub const SIP: i32 = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Thing {
    Gold(u32),
    Potion,
    Key,
    Crown,
}

impl Thing {
    pub fn sign(self) -> char {
        match self {
            Thing::Gold(_) => '$',
            Thing::Potion => '!',
            Thing::Key => 'k',
            Thing::Crown => '*',
        }
    }

    pub fn name(self) -> String {
        match self {
            Thing::Gold(amount) => format!("{amount} gold"),
            Thing::Potion => "a potion".to_string(),
            Thing::Key => "a key".to_string(),
            Thing::Crown => "the crown".to_string(),
        }
    }
}

pub fn pick_up(game: &mut Game) {
    todo!()
}

pub fn drink(game: &mut Game) -> bool {
    todo!()
}

pub fn open_door(game: &mut Game, door: Place) -> bool {
    todo!()
}
