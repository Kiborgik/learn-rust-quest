fn main() {
    let max_hp: u8 = 300;
    let speed: i32 = 1.5;
    let is_alive: bool = "true";
    let rune: char = "R";
    let position: (i32, i32) = (10, -3);
    let inventory: [&str; 3] = ["sword", "shield", "potion"];

    println!("HP: {max_hp}, speed: {speed}, alive: {is_alive}, rune: {rune}");
    println!("Position: x={} y={}", position.0, position.0);
    println!("Last item: {}", inventory[3]);

    let pocket_gold: u32 = 1234;
    let royal_vault: u64 = 10_000_000_000;
    let treasury: u64 = pocket_gold + royal_vault;
    println!("Treasury: {treasury}");

    let rage: u8 = 250;
    let berserk = rage + 10;
    println!("Rage: {berserk}");
}
