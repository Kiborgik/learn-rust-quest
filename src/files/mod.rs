mod checks;
mod solve;
mod starters;
mod versions;
mod workspace;

pub use checks::own_code;
#[cfg(test)]
pub use solve::solve;
pub use solve::{Solved, solution};
pub use starters::{EDITION, Piece, pieces};
pub use workspace::{empty, files_under, has_update, newest_change, put, restore, restore_all, snapshot, sync};

use crate::world::Quest;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

pub const BACKUP: &str = ".quest/backup";
#[cfg(test)]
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

pub fn home() -> PathBuf {
    HOME.get().cloned().unwrap_or_else(usual_home)
}

#[cfg(not(test))]
fn usual_home() -> PathBuf {
    repo().into()
}

#[cfg(test)]
fn usual_home() -> PathBuf {
    let thread = std::thread::current();
    let test = thread.name().and_then(|name| name.rsplit("::").next()).expect("the thread of a test has its name");
    repo().join(TEST_HOME).join(test)
}

pub fn starters() -> PathBuf {
    repo().join("starters")
}

fn source_of(quest: &Quest) -> PathBuf {
    if quest.is_own() { home() } else { starters() }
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
pub fn empty_home() {
    for file in files_under(&exercises()).unwrap_or_default() {
        let _ = std::fs::remove_file(exercises().join(file));
    }
    let _ = std::fs::remove_dir_all(save_folder());
    let _ = std::fs::remove_dir_all(home().join(crate::world::OWN_FOLDER));
}
