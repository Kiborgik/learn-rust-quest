use crate::dice::Die;
use rand::Rng;

#[derive(Debug, Clone, PartialEq)]
pub struct Roll {
    pub count: u32,
    pub die: Die,
    pub bonus: i32,
}

#[derive(Debug, PartialEq)]
pub enum ParseError {
    Empty,
    MissingD,
    BadNumber(String),
    BadDie(u32),
}

pub fn parse(text: &str) -> Result<Roll, ParseError> {
    todo!()
}

impl Roll {
    pub fn min(&self) -> i32 {
        todo!()
    }

    pub fn max(&self) -> i32 {
        todo!()
    }

    pub fn roll(&self, rng: &mut impl Rng) -> i32 {
        todo!()
    }

    pub fn notation(&self) -> String {
        todo!()
    }
}
