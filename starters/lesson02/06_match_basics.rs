fn rarity(roll: u32) -> &'static str {
    match roll {
        1 => "cursed",
        2..=14 => "common",
        15..19 => "rare",
        20 => "legendary",
    }
}

fn coins_for(enemy_level: u32) -> u32 {
    todo!()
}

fn main() {
    for roll in [1, 7, 19, 20, 42] {
        println!("Rolled {roll}: {}", rarity(roll));
    }
    println!("A level 8 goblin drops {} coins", coins_for(8));
}
