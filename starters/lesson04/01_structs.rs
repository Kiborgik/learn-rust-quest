struct Adventurer {
    name: String,
    class: String,
    level: u32,
    active: bool,
}

fn register(name: String, class: String) -> Adventurer {
    Adventurer { name, class, level: 1 }
}

fn main() {
    let hero = register(String::from("Ferris"), String::from("Crabsmith"));
    hero.level += 2;

    println!("{} the {} (level {})", hero.name, hero.class, hero.level);
    println!("Active: {}", hero.active);
}
