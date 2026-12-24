struct Guild {
    name: String,
    members: u32,
    gold: u32,
}

impl Guild {
    const MAX_MEMBERS: u32 = 50;

    fn new(name: &str) -> Guild {
        Guild { name, members: 1, gold: 100 }
    }

    fn recruit(&mut self) -> bool {
        if self.members >= MAX_MEMBERS {
            return false;
        }
        self.members += 1;
        true
    }
}

impl Guild {
    fn founders() -> Self {
        todo!()
    }
}

fn main() {
    let mut g = Guild::new("Crabs");
    g.recruit();
    println!("{} has {} members and {} gold", g.name, g.members, g.gold);
}
