use itertools::Itertools;
use regex::Regex;
use std::sync::LazyLock;

#[derive(Debug, Clone, PartialEq)]
pub struct Hit {
    pub round: u32,
    pub hero: String,
    pub foe: String,
    pub damage: u32,
    pub crit: bool,
}

pub fn parse(log: &str) -> Vec<Hit> {
    todo!()
}

pub fn damage_by_hero(hits: &[Hit]) -> Vec<(String, u32)> {
    todo!()
}

pub fn damage_per_round(hits: &[Hit]) -> Vec<(u32, u32)> {
    todo!()
}

pub fn crit_heroes(hits: &[Hit]) -> String {
    todo!()
}

pub fn report(log: &str) -> String {
    todo!()
}
