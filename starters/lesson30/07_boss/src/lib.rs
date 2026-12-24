#[cfg(doctest)]
#[doc = include_str!("visitors.md")]
mod visitors {}

#[derive(Debug, Clone, Copy)]
pub struct Gold(pub u32);

impl From<Gold> for u32 {
    fn from(gold: Gold) -> u32 {
        gold.0
    }
}

#[derive(Debug, Clone, Default)]
pub struct Plan {
    pub name: String,
    pub towers: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Castle {
    pub name: String,
    pub towers: Vec<String>,
    pub gold: u32,
    pub at_war: bool,
}

impl Plan {
    pub fn name(mut self, name: impl Into<String>) -> Plan {
        self.name = name.into();
        self
    }

    pub fn tower(mut self, tower: impl Into<String>) -> Plan {
        self.towers.push(tower.into());
        self
    }

    pub fn build(self) -> Castle {
        assert!(!self.name.is_empty(), "a castle needs a name");
        Castle { name: self.name, towers: self.towers, gold: 0, at_war: false }
    }
}

impl Castle {
    pub fn plan() -> Plan {
        Plan::default()
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn towers(&self) -> &[String] {
        &self.towers
    }

    pub fn donate(&mut self, gold: impl Into<u32>) -> Gold {
        self.gold += gold.into();
        Gold(self.gold)
    }

    pub fn start_war(&self) -> Castle {
        assert!(!self.at_war, "one war at a time");
        Castle { at_war: true, ..self.clone() }
    }

    pub fn make_peace(&self) -> Castle {
        Castle { at_war: false, ..self.clone() }
    }

    pub fn feast(&self) -> String {
        assert!(!self.at_war, "a feast in the middle of a war");
        format!("music in {}", self.name)
    }
}
