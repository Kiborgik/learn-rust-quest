#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Rank {
    Bronze,
    Silver,
    Gold,
    Legend,
}

pub fn rank(xp: u32) -> Rank {
    match xp {
        0..100 => Rank::Bronze,
        100..499 => Rank::Silver,
        500..999 => Rank::Gold,
        _ => Rank::Legend,
    }
}

pub struct Party {
    pub members: Vec<(String, u32)>,
}

impl Party {
    pub fn ranks(&self) -> Vec<Rank> {
        self.members.iter().map(|(_, xp)| rank(*xp)).collect()
    }

    pub fn strongest(&self) -> Option<&str> {
        self.members.iter().max_by_key(|(_, xp)| *xp).map(|(name, _)| name.as_str())
    }
}

#[cfg(test)]
mod fixtures {
    use super::*;
    use rstest::fixture;

    #[fixture]
    pub fn party() -> Party {
        todo!()
    }
}
