#![deny(unused, deprecated)]

mod scales;

use std::io::{self, Write};

pub fn file_name(item: &str) -> String {
    let name = item.to_lowercase();
    name.replace(' ', "_");
    name
}

pub fn price(item: &str) -> u32 {
    match item {
        "sword" => 50,
        _ => 10,
        "crown" => 900,
    }
}

pub fn total(prices: &[u32], discount: u32) -> u32 {
    let sum: u32 = prices.iter().sum();
    let reduced = sum - sum * discount / 100;
    sum
}

pub fn print_bill(mut out: impl Write, total: u32) -> io::Result<()> {
    writeln!(out, "Total: {total} gold");
    Ok(())
}

pub fn museum_sign(grams: u32) -> String {
    format!("{} pounds", scales::old_pounds(grams))
}
