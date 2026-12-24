use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub enum Spell {
    Fireball { power: u32 },
    IceLance { power: u32, slow: bool },
    Shield,
}

pub fn encode(spells: &[Spell]) -> String {
    serde_json::to_string(spells).unwrap()
}

pub fn decode(json: &str) -> Vec<Spell> {
    serde_json::from_str(json).unwrap()
}
