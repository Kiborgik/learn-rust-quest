use std::num::ParseIntError;

fn total_damage(input: &str) -> Result<u32, ParseIntError> {
    let (a, b) = input.split_once(',').unwrap();
    let a: u32 = a.trim().parse();
    let b: u32 = b.trim().parse();
    Ok(a + b)
}

fn stat_sum(stats: &str) -> Result<u32, ParseIntError> {
    todo!()
}

fn last_word_len(text: &str) -> Option<usize> {
    todo!()
}

fn main() {
    println!("{:?}", total_damage("12,30"));
    println!("{:?}", stat_sum("str=5 dex=7"));
    println!("{:?}", last_word_len("go west"));
}
