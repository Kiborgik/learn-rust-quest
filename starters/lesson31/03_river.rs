#[cfg(test)]
mod cellar;

use std::io::{self, Read};

fn first_dragon(mut river: impl Read) -> io::Result<Option<usize>> {
    let mut all = String::new();
    river.read_to_string(&mut all)?;
    Ok(all.lines().position(|line| line.contains("dragon")).map(|n| n + 1))
}

fn count_dragons(river: impl Read) -> io::Result<usize> {
    todo!()
}

fn main() {
    println!("{:?}", first_dragon("a duck\na dragon\na dog".as_bytes()));
}
