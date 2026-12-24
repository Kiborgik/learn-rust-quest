trait Craft {
    fn product(&self) -> String;
    fn cost(&self) -> u32;
}

struct Blacksmith {
    skill: u32,
}

struct Alchemist {
    potions_brewed: u32,
}

impl Craft for Blacksmith {
    fn product(&self) -> String {
        String::from("Sword")
    }
}

fn main() {
    let b = Blacksmith { skill: 3 };
    println!("{} costs {}", b.product(), b.cost());
}
