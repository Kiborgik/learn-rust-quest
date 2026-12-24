use std::str::FromStr;

#[derive(Debug, Clone, PartialEq)]
pub struct Fight {
    pub kind: FightKind,
    pub unit: String,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FightKind {
    Tests,
    Errors,
    Lines,
    Phases(u32),
    Score(u32),
}

impl Default for Fight {
    fn default() -> Self {
        Fight { kind: FightKind::Tests, unit: "heads".into() }
    }
}

impl FromStr for Fight {
    type Err = String;

    fn from_str(text: &str) -> Result<Fight, String> {
        let words: Vec<&str> = text.split_whitespace().collect();
        let (kind, unit) = match words[..] {
            ["tests", unit] => (FightKind::Tests, unit),
            ["errors", unit] => (FightKind::Errors, unit),
            ["lines", unit] => (FightKind::Lines, unit),
            ["phases", count, unit] => (FightKind::Phases(number(count)?), unit),
            ["score", total, unit] => (FightKind::Score(number(total)?), unit),
            _ => return Err(format!("unknown fight: {text}")),
        };
        Ok(Fight { kind, unit: unit.to_string() })
    }
}

fn number(text: &str) -> Result<u32, String> {
    text.parse().map_err(|_| format!("bad number in a fight: {text}"))
}
