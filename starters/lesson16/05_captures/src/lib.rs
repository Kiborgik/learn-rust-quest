use regex::{Captures, Regex};
use std::collections::HashMap;
use std::sync::LazyLock;

#[derive(Debug, PartialEq)]
pub struct Hit {
    pub hero: String,
    pub foe: String,
    pub damage: u32,
}

static HIT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?<hero>\w+) hits (?<foe>\w+) for (?<dmg>\d+)").unwrap());

static VAR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\{(?<key>\w+)\}").unwrap());

pub fn parse_hit(line: &str) -> Option<Hit> {
    todo!()
}

pub fn fill(template: &str, vars: &HashMap<&str, String>) -> String {
    todo!()
}
