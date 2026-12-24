use serde::Deserialize;

#[derive(Debug, Deserialize, PartialEq)]
pub struct Hero {
    pub name: String,
    pub health: u32,
    pub kind: String,
}

pub fn parse_save(json: &str) -> Result<Hero, serde_json::Error> {
    serde_json::from_str(json)
}
