use std::fmt;

#[derive(Debug, PartialEq)]
struct Target {
    hp: u32,
    max_hp: u32,
    frozen: bool,
}

impl Target {
    fn new(hp: u32) -> Self {
        Target { hp, max_hp: hp, frozen: false }
    }
}

fn main() {
    let mut dummy = Target::new(100);
    Fireball { power: 30 }.cast(&mut dummy);
    println!("{dummy:?}");
}
