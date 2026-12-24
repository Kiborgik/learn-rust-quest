use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct Settings {
    pub music_volume: u8,
    pub show_hints: bool,
    pub nickname: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { music_volume: 7, show_hints: true, nickname: None }
    }
}

pub fn load(json: &str) -> Settings {
    serde_json::from_str(json).unwrap()
}

pub fn save(s: &Settings) -> String {
    serde_json::to_string(s).unwrap()
}
