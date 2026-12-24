use serde::Deserialize;

#[derive(Debug, Deserialize, PartialEq)]
pub enum Difficulty {
    Easy,
    Normal,
    Hard,
}

#[derive(Debug, Deserialize)]
pub struct Keys {
    pub hint: char,
    pub quit: char,
}

#[derive(Debug, Deserialize)]
pub struct Member {
    pub name: String,
    pub level: u32,
}

#[derive(Debug, Deserialize)]
pub struct Config {
    pub title: String,
    pub difficulty: Difficulty,
    pub keys: Keys,
}

pub fn load(text: &str) -> Result<Config, toml::de::Error> {
    toml::from_str(text)
}
