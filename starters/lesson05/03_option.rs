fn find_treasure(chest: u32) -> Option<u32> {
    match chest {
        1 => 50,
        2 => 120,
        3 => 7,
        _ => None,
    }
}

fn gold_or_nothing(chest: u32) -> u32 {
    find_treasure(chest) + 0
}

fn double_treasure(chest: u32) -> Option<u32> {
    todo!()
}

fn main() {
    for chest in 0..5 {
        println!("Chest {chest}: {:?}", find_treasure(chest));
    }
}
