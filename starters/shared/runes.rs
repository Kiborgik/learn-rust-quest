use crate::tally::tick;
use std::cmp::Ordering;
use std::hash::{Hash, Hasher};

#[derive(Debug, Clone, Copy)]
pub struct Rune(pub u32);

impl PartialEq for Rune {
    fn eq(&self, other: &Rune) -> bool {
        tick();
        self.0 == other.0
    }
}

impl Eq for Rune {}

impl Ord for Rune {
    fn cmp(&self, other: &Rune) -> Ordering {
        tick();
        self.0.cmp(&other.0)
    }
}

impl PartialOrd for Rune {
    fn partial_cmp(&self, other: &Rune) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Hash for Rune {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}
