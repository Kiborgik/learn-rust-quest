#[derive(Debug, PartialEq)]
enum Element {
    Fire,
    Water,
    Earth,
}

#[derive(Debug)]
enum Creature {
    Slime { hp: u32 },
    Elemental(Element, u32),
    Dragon { name: String, heads: u32 },
    Ghost,
}

fn threat(c: &Creature) -> u32 {
    match c {
        Creature::Slime { hp } => hp / 10,
        Creature::Elemental(_, power) => *power,
        Creature::Elemental(Element::Fire, power) => power * 3,
        Creature::Dragon { heads, .. } => heads * 100,
    }
}

fn name(c: &Creature) -> String {
    todo!()
}

fn main() {
    let foes = [
        Creature::Slime { hp: 55 },
        Creature::Elemental(Element::Fire, 7),
        Creature::Dragon { name: String::from("Smaug"), heads: 3 },
        Creature::Ghost,
    ];
    for f in &foes {
        println!("{}: threat {}", name(f), threat(f));
    }
}
