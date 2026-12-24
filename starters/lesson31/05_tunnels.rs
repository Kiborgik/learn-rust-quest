#[cfg(test)]
mod cellar;

use std::path::{Path, PathBuf};
use std::{fs, io};

fn treasures(folder: &Path) -> io::Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if path.extension().is_some_and(|ending| ending == "gold") {
            found.push(path);
        }
    }
    Ok(found)
}

fn weight(folder: &Path) -> io::Result<u64> {
    todo!()
}

fn main() {
    println!("{:?}", treasures(Path::new(".")));
}
