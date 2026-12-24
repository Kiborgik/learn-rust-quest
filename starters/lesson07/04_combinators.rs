use std::collections::HashMap;

fn inventory() -> HashMap<&'static str, u32> {
    let mut m = HashMap::new();
    m.insert("arrows", 20);
    m.insert("potions", 3);
    m
}

fn doubled(item: &str) -> Option<u32> {
    inventory().get(item).copied() * 2
}

fn require(item: &str) -> Result<u32, String> {
    todo!()
}

fn parse_arrows(text: &str) -> Result<u32, String> {
    todo!()
}

fn quiver_size(text: &str) -> Option<u32> {
    let checked = |n: u32| if n % 10 == 0 && n <= 30 && n > 0 { Some(n) } else { None };
    todo!()
}

fn count_or_zero(item: &str) -> u32 {
    todo!()
}

fn enter(level: u32) -> Result<&'static str, &'static str> {
    todo!()
}

fn main() {
    println!("{:?}", doubled("arrows"));
    println!("{:?}", require("bombs"));
    println!("{:?}", parse_arrows("x"));
    println!("{:?}", quiver_size("20"));
    println!("{}", count_or_zero("potions"));
    println!("{:?}", enter(4));
}
