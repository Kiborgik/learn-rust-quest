fn damage(attack: u32, defense: u32) -> u32 {
    attack - defense;
}

fn heal(hp, potion) -> u32 {
    hp + potion
}

fn main() {
    println!("You deal {} damage!", damage(30, 12));
    println!("You heal to {} HP!", heal(40, 25));
    println!("Your purse: {} gold", gold_after_battle(10, 3));
}
