use std::fmt;
use std::ops::Add;

#[derive(Debug, PartialEq, Clone, Copy)]
struct Gold(u32);

#[derive(Debug, PartialEq)]
struct Settings {
    difficulty: String,
    volume: u8,
}

#[derive(Debug)]
enum Rank {
    Bronze,
    Silver,
    Gold,
}

fn main() {
    let total = Gold(10) + Gold::from(5);
    println!("Total: {total}");
}
