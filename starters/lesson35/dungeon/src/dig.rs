use crate::game::Game;
use crate::map::Place;

pub const SIZE: (i32, i32) = (60, 18);
pub const LAST: u32 = 5;

pub struct Dice(u64);

impl Dice {
    pub fn new(seed: u64) -> Dice {
        Dice(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    pub fn roll(&mut self, low: i32, high: i32) -> i32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        low + ((self.0 >> 33) as i32) % (high - low + 1)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Room {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl Room {
    pub fn random(dice: &mut Dice) -> Room {
        let (width, height) = (dice.roll(4, 10), dice.roll(3, 5));
        let x = dice.roll(1, SIZE.0 - width - 1);
        let y = dice.roll(1, SIZE.1 - height - 1);
        Room { x, y, width, height }
    }

    pub fn center(self) -> Place {
        (self.x + self.width / 2, self.y + self.height / 2)
    }

    pub fn is_too_close(self, other: Room) -> bool {
        let apart = |a: i32, a_size: i32, b: i32, b_size: i32| a > b + b_size || b > a + a_size;
        !apart(self.x, self.width, other.x, other.width) && !apart(self.y, self.height, other.y, other.height)
    }
}

pub fn dig(seed: u64, depth: u32) -> Game {
    todo!()
}
