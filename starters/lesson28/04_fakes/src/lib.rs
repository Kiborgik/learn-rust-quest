use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

pub const DAY: u64 = 24 * 60 * 60;
pub const PRICE_PER_NIGHT: u64 = 10;

pub trait Clock {
    fn now(&self) -> u64;
}

pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> u64 {
        SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs()
    }
}

pub struct Inn {
    guests: HashMap<String, u64>,
}

impl Inn {
    pub fn new() -> Inn {
        Inn { guests: HashMap::new() }
    }

    pub fn check_in(&mut self, hero: &str) {
        self.guests.insert(hero.to_string(), SystemClock.now());
    }

    pub fn check_out(&mut self, hero: &str) -> Option<u64> {
        let since = self.guests.remove(hero)?;
        let stayed = SystemClock.now() - since;
        let nights = stayed.div_ceil(DAY).max(1);
        Some(nights * PRICE_PER_NIGHT)
    }
}
