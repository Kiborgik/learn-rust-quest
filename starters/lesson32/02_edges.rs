#[cfg(test)]
mod mimics;

fn ticket(age: u32) -> u32 {
    match age {
        0..6 => 0,
        6..18 => 5,
        18..65 => 10,
        _ => 7,
    }
}

fn examine(ticket: fn(u32) -> u32) {
    assert_eq!(ticket(30), 10);
}

fn main() {
    examine(ticket);
    println!("The real one passes.");
}
