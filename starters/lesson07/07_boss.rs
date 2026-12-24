use std::collections::HashMap;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug, PartialEq)]
struct Pass {
    name: String,
    level: u32,
    guild: String,
}

#[derive(Debug, PartialEq)]
enum PassError {
    Malformed(String),
    MissingField(&'static str),
    BadLevel(ParseIntError),
    TooLowLevel { level: u32, required: u32 },
}

fn fields(text: &str) -> HashMap<&str, &str> {
    let mut fields = HashMap::new();
    for field in text.split(';') {
        let (key, value) = field.split_once('=').unwrap();
        fields.insert(key, value);
    }
    fields
}

fn parse_pass(text: &str) -> Pass {
    let fields = fields(text);
    Pass {
        name: fields.get("name").unwrap().to_string(),
        level: fields.get("level").unwrap().parse().unwrap(),
        guild: fields.get("guild").unwrap().to_string(),
    }
}

fn enter(text: &str) -> String {
    let pass = parse_pass(text);
    if pass.level < 10 {
        panic!("level {} is too low", pass.level);
    }
    format!("Welcome, {} of {}!", pass.name, pass.guild)
}

fn main() {
    println!("{:?}", enter("name=Ferris;level=12;guild=Crabs"));
}
