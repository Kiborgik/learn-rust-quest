#[cfg(test)]
mod mimics;

fn bigger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

fn examine(bigger: fn(i32, i32) -> i32) {
    assert_eq!(bigger(7, 7), 7);
}

fn main() {
    examine(bigger);
    println!("The real one passes.");
}
