fn rune_count(spell: String) -> usize {
    spell.len()
}

fn is_fire_spell(spell: String) -> bool {
    spell.starts_with("Fire")
}

fn main() {
    let spell = String::from("Fireball");
    println!("{} runes", rune_count(&spell));
    println!("fire? {}", is_fire_spell(&spell));
    println!("Still in my spellbook: {spell}");
}
