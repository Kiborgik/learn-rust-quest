#[cfg(test)]
mod cellar;

use std::path::Path;
use std::{fs, io};

fn save_score(path: &Path, score: u32) -> io::Result<()> {
    todo!()
}

fn load_score(path: &Path) -> io::Result<u32> {
    let text = fs::read_to_string(path)?;
    Ok(text.parse().unwrap_or(0))
}

fn main() {
    println!("{:?}", load_score(Path::new("no-such-file.txt")));
}
