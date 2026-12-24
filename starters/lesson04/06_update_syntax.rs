#[derive(Debug, Clone, PartialEq)]
struct Armor {
    name: String,
    defense: u32,
    weight: u32,
    enchanted: bool,
}

fn base_armor() -> Armor {
    Armor { name: String::from("Iron Plate"), defense: 10, weight: 20, enchanted: false }
}

fn enchant(base: &Armor) -> Armor {
    Armor { enchanted: true, defense: base.defense + 5, ..base }
}

fn lighten() -> (Armor, Armor) {
    let heavy = base_armor();
    let light = Armor { weight: 5, ..heavy };
    (heavy, light)
}

fn summary(armor: &Armor) -> String {
    todo!()
}

fn main() {
    let base = base_armor();
    println!("{:?}", enchant(&base));
    println!("{:?}", lighten());
    println!("{}", summary(&base));
}
