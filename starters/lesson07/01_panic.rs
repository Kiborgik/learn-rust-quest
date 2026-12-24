fn cross_bridge(weight: u32) -> &'static str {
    "crossed"
}

fn find_door(room: u32) -> Option<u32> {
    if room == 3 { Some(42) } else { None }
}

fn secret_door(room: u32) -> u32 {
    find_door(room).unwrap()
}

fn alarm(gate: u32) {
    println!("intruder at gate {gate}");
}

fn toll(gate: u32, coins: u32) -> u32 {
    match coins {
        0 | 1 => alarm(gate),
        coins => coins - 2,
    }
}

fn main() {
    println!("{}", cross_bridge(50));
    println!("door code: {}", secret_door(3));
    println!("change: {}", toll(7, 5));
}
