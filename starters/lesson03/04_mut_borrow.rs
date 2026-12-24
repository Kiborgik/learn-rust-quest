fn add_gold(purse: &u32, amount: u32) {
    *purse += amount;
}

fn forge() -> String {
    let mut blade = String::from("Blade");
    let first = &mut blade;
    let second = &mut blade;
    first.push_str(" +1");
    second.push_str(" +2");
    blade
}

fn polish() -> usize {
    let mut armor = String::from("Armor");
    let before = &armor;
    armor.push_str(" (shiny)");
    println!("Before polishing: {before}");
    armor.len()
}

fn main() {
    let mut purse = 10;
    add_gold(&mut purse, 5);
    println!("Purse: {purse}");
    println!("Forged: {}", forge());
    println!("Polished length: {}", polish());
}
