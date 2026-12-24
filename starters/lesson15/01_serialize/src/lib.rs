use serde::Serialize;

#[derive(Debug)]
pub struct Item {
    pub name: String,
    pub weight: u32,
}

#[derive(Debug)]
pub struct Hero {
    pub name: String,
    pub level: u32,
    pub alive: bool,
    pub items: Vec<Item>,
}

pub fn to_json(hero: &Hero) -> String {
    serde_json::to_string(hero).unwrap()
}

pub fn to_pretty(hero: &Hero) -> String {
    todo!()
}
