fn shout(s: String) {
    println!("{s}!");
}

fn main() {
    let hp = 100;
    let backup = hp;
    println!("hp={hp}, backup={backup}");

    let pos = (3, 4);
    let saved = pos;
    println!("pos={:?}, saved={:?}", pos, saved);

    let spell = String::from("Fireball");
    let scroll = spell;
    println!("spell={spell}, scroll={scroll}");

    let war_cry = String::from("For the crab");
    shout(war_cry);
    shout(war_cry);

    let mut original = String::from("Shield");
    let copy = original.clone();
    original.push_str(" +1");
    println!("original={original}, copy={copy}");
}
