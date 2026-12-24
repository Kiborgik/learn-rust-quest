#[derive(Debug, Clone, PartialEq)]
pub struct Hero {
    pub name: String,
    pub level: u32,
}

#[derive(Debug, Default, PartialEq)]
pub struct Party {
    heroes: Vec<Hero>,
}

impl Party {
    pub fn len(&self) -> usize {
        self.heroes.len()
    }
}

pub fn hero(name: &str, level: u32) -> Hero {
    Hero { name: name.to_string(), level }
}

fn main() {
    let party = Party::default();
    println!("{} heroes", party.len());
}
