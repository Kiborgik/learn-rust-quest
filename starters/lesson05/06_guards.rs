struct Hero {
    name: String,
    hp: u32,
    mana: u32,
    level: u32,
}

fn classify(n: i32) -> &'static str {
    todo!()
}

fn level_badge(level: u32) -> String {
    match level {
        0 => String::from("Unranked"),
        1..=9 => format!("Rookie {l}"),
        10..=49 => format!("Veteran {l}"),
        l => format!("Master {l}"),
    }
}

fn judge(roll: u32, lucky: bool) -> &'static str {
    match (roll, lucky) {
        (r, _) if r >= 15 => "hit",
        (20, _) => "critical",
        (r, true) if r >= 10 => "lucky hit",
        (1, false) => "fumble",
        _ => "miss",
    }
}

fn status(hero: &Hero) -> &'static str {
    todo!()
}

fn main() {
    println!("{}", classify(-3));
    println!("{}", level_badge(12));
    println!("{}", judge(20, false));
    let h = Hero { name: String::from("Ferris"), hp: 10, mana: 0, level: 3 };
    println!("{} is {}", h.name, status(&h));
}
