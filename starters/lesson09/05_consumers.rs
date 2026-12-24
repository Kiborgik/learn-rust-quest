mod fish;

use fish::{Fish, catch};

fn total_weight(fish: &[Fish]) -> u32 {
    todo!()
}

fn heaviest(fish: &[Fish]) -> Option<&'static str> {
    todo!()
}

fn any_over(fish: &[Fish], limit: u32) -> bool {
    todo!()
}

fn index_of(fish: &[Fish], name: &str) -> Option<usize> {
    todo!()
}

fn valid_total(log: &[&str]) -> u32 {
    todo!()
}

fn product(nums: &[u64]) -> u64 {
    todo!()
}

fn all_chars(words: &[&str]) -> String {
    todo!()
}

fn main() {
    println!("{}", total_weight(&catch()));
    println!("{:?}", heaviest(&catch()));
}
