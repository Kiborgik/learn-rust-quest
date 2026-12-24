use crate::notation::{ParseError, Roll, parse};
use rand::Rng;

#[derive(Debug)]
pub struct Tower {
    pub rolls: Vec<Roll>,
}

impl Tower {
    pub fn parse(text: &str) -> Result<Tower, ParseError> {
        todo!()
    }

    pub fn max_total(&self) -> i32 {
        todo!()
    }

    pub fn roll_all(&self, rng: &mut impl Rng) -> Vec<i32> {
        todo!()
    }
}
