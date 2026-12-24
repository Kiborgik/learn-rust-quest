#[cfg(test)]
mod mimics;

pub fn assert_alive(name: &str, hp: i32) {
    assert!(hp > 0, "{name} is dead");
}

pub fn assert_close(a: f64, b: f64) {
    assert_eq!(a, b);
}

fn main() {
    assert_alive("Ferris", 40);
    println!("{}", 0.1 + 0.2);
}
