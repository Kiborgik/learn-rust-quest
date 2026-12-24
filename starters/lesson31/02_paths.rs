use std::path::{Path, PathBuf};

fn save_path(folder: &Path, hero: &str) -> PathBuf {
    todo!()
}

fn backup_of(path: &Path) -> PathBuf {
    todo!()
}

fn hero_of(path: &Path) -> Option<&str> {
    todo!()
}

fn main() {
    let path = save_path(Path::new("saves"), "Ferris");
    println!("{} {}", path.display(), backup_of(&path).display());
}
