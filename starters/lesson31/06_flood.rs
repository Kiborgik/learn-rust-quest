#[cfg(test)]
mod cellar;

use std::fs::File;
use std::io;
use std::path::Path;

fn save(path: &Path, write: impl FnOnce(&mut File) -> io::Result<()>) -> io::Result<()> {
    let mut file = File::create(path)?;
    write(&mut file)
}

fn main() {
    println!("Run the check to flood the cellar.");
}
