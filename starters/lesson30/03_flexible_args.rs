pub struct Party {
    name: String,
    members: Vec<String>,
}

impl Party {
    pub fn new(name: String) -> Party {
        Party { name, members: Vec::new() }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn add(&mut self, hero: String) {
        self.members.push(hero);
    }

    pub fn add_all(&mut self, heroes: Vec<String>) {
        for h in heroes {
            self.add(h);
        }
    }

    pub fn has(&self, hero: &String) -> bool {
        self.members.iter().any(|m| m == hero)
    }

    pub fn len(&self) -> usize {
        self.members.len()
    }
}

fn main() {
    let mut p = Party::new(String::from("Iron Crabs"));
    p.add(String::from("Ferris"));
    println!("{} has {} members", p.name(), p.len());
}
