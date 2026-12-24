mod capture;
mod castle;

use castle::{ROOMS, SERVANTS, walk};

pub const SABOTEUR: &str = "nobody";
pub const ROBBED_ROOMS: [u32; 3] = [0, 0, 0];

pub fn night() -> u32 {
    let mut vault = 0;
    for name in SERVANTS {
        let mut gold = 100;
        for room in 1..=ROOMS {
            gold = walk(name, room, gold);
        }
        vault += gold;
    }
    vault
}
