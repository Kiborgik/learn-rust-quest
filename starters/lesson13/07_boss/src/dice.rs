use rand::{Rng, RngExt};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Die {
    sides: u32,
}

impl Die {
    pub fn new(sides: u32) -> Option<Die> {
        todo!()
    }

    pub fn sides(&self) -> u32 {
        self.sides
    }

    pub fn roll(&self, rng: &mut impl Rng) -> u32 {
        todo!()
    }
}
