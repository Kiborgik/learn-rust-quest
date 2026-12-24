mod checks;
#[cfg(test)]
mod solve;
mod starters;
mod versions;
mod workspace;

#[cfg(test)]
pub use solve::solve;
pub use starters::{EDITION, Piece, pieces};
pub use workspace::{files_under, has_update, newest_change, restore, restore_all, sync};

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

pub const BACKUP: &str = ".quest/backup";
const TEST_HOME: &str = "target/test-home";

static HOME: OnceLock<PathBuf> = OnceLock::new();

pub fn set_home(folder: &str) {
    let _ = HOME.set(std::path::absolute(folder).unwrap_or_else(|_| folder.into()));
}

pub fn short(path: &Path) -> String {
    path.strip_prefix(home()).unwrap_or(path).display().to_string().replace('\\', "/")
}

pub fn repo() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

pub fn home() -> &'static Path {
    HOME.get_or_init(|| if cfg!(test) { repo().join(TEST_HOME) } else { repo().into() })
}

pub fn starters() -> PathBuf {
    repo().join("starters")
}

pub fn exercises() -> PathBuf {
    home().join("exercises")
}

pub fn save_folder() -> PathBuf {
    home().join(".quest")
}

pub fn build_folder() -> PathBuf {
    home().join("target")
}

#[cfg(test)]
pub fn empty_home() -> std::sync::MutexGuard<'static, ()> {
    static ONE_AT_A_TIME: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let guard = ONE_AT_A_TIME.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    assert!(home().ends_with(TEST_HOME), "tests stay away from the player's files");
    for file in files_under(&exercises()).unwrap_or_default() {
        let _ = std::fs::remove_file(exercises().join(file));
    }
    let _ = std::fs::remove_dir_all(save_folder());
    guard
}
