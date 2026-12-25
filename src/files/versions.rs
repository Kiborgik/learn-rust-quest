use crate::dice;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::PathBuf;
use std::sync::LazyLock;
use std::{fs, io};

const HISTORY: &str = include_str!("../starter_hashes.txt");

static KNOWN: LazyLock<HashSet<(String, u64)>> = LazyLock::new(|| parse(HISTORY).collect());

pub fn content_hash(data: &[u8]) -> u64 {
    let same_on_every_system: Vec<u8> = data.iter().copied().filter(|&b| b != b'\r').collect();
    dice::hash(&same_on_every_system)
}

fn parse(text: &str) -> impl Iterator<Item = (String, u64)> {
    text.lines().filter_map(|line| {
        let (hash, path) = line.split_once(' ')?;
        Some((path.to_string(), u64::from_str_radix(hash, 16).ok()?))
    })
}

#[derive(Default)]
pub struct Versions {
    copied_from: BTreeMap<String, u64>,
}

fn player_file() -> PathBuf {
    super::save_folder().join("starters.txt")
}

impl Versions {
    pub fn load() -> Versions {
        let text = fs::read_to_string(player_file()).unwrap_or_default();
        Versions { copied_from: parse(&text).collect() }
    }

    pub fn paths(&self) -> BTreeSet<String> {
        let published = KNOWN.iter().map(|(path, _)| path);
        self.copied_from.keys().chain(published).cloned().collect()
    }

    pub fn is_untouched(&self, path: &str, now: u64) -> bool {
        self.copied_from.get(path) == Some(&now) || KNOWN.contains(&(path.to_string(), now))
    }

    pub fn is_outdated(&self, path: &str, starter: u64) -> bool {
        match self.copied_from.get(path) {
            Some(base) => *base != starter,
            None => KNOWN.iter().any(|(known, hash)| known == path && *hash != starter),
        }
    }

    pub fn set(&mut self, path: &str, starter: u64) {
        self.copied_from.insert(path.to_string(), starter);
    }

    pub fn follow(&mut self, old: &str, new: &str, now: u64) {
        let base = if self.is_untouched(old, now) { Some(now) } else { self.copied_from.get(old).copied() };
        self.forget(old);
        self.copied_from.extend(base.map(|hash| (new.to_string(), hash)));
    }

    pub fn forget(&mut self, path: &str) {
        self.copied_from.remove(path);
    }

    pub fn save(&self) -> io::Result<()> {
        let lines: String = self.copied_from.iter().map(|(path, hash)| format!("{hash:016x} {path}\n")).collect();
        super::workspace::write(&player_file(), lines.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_ignores_line_endings() {
        assert_eq!(content_hash(b"a\r\nb\r\n"), content_hash(b"a\nb\n"));
        assert_ne!(content_hash(b"a\nb\n"), content_hash(b"a\nc\n"));
    }

    #[test]
    fn first_releases_count_as_known() {
        let versions = Versions::default();
        let (path, hash) = KNOWN.iter().next().unwrap();
        assert!(versions.is_untouched(path, *hash) && !versions.is_untouched(path, hash + 1));
        assert!(versions.is_outdated(path, hash + 1) && !versions.is_outdated("lesson99/new.rs", 1));
    }
}
