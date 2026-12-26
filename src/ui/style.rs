use super::plain;
use std::fmt::Display;

use super::skin::{Role, colored, dress, paint};

pub type Style = fn(String) -> String;

pub fn bold(s: impl Display) -> String {
    paint("1", s)
}
pub fn soft(s: impl Display) -> String {
    colored(Role::Soft, s)
}
pub fn bad(s: impl Display) -> String {
    colored(Role::Bad, s)
}
pub fn good(s: impl Display) -> String {
    colored(Role::Good, s)
}
pub fn gold(s: impl Display) -> String {
    colored(Role::Gold, s)
}
pub fn link(s: impl Display) -> String {
    colored(Role::Link, s)
}
pub fn foe(s: impl Display) -> String {
    colored(Role::Foe, s)
}
pub fn you(s: impl Display) -> String {
    colored(Role::You, s)
}

pub fn as_is(s: String) -> String {
    s
}

pub fn file_link(path: &std::path::Path, text: impl Display) -> String {
    if plain() {
        return text.to_string();
    }
    let path = path.to_string_lossy().replace('\\', "/");
    let safe = |b: u8| if b.is_ascii_graphic() && b != b'%' { char::from(b).into() } else { format!("%{b:02X}") };
    let url: String = path.trim_start_matches("//?/").bytes().map(safe).collect();
    let sep = if url.starts_with('/') { "" } else { "/" };
    format!("\x1b]8;;file://{sep}{url}\x1b\\{text}\x1b]8;;\x1b\\")
}

pub fn window_title(text: &str) {
    if !plain() {
        put!("\x1b]0;{text}\x07");
    }
}

pub fn show(s: &str) -> String {
    if plain() { crate::ansi::strip(s) } else { dress(s) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_survive_spaces_and_accents() {
        let link = file_link(std::path::Path::new("my games/é.rs"), "here");
        assert!(link.contains("file:///my%20games/%C3%A9.rs") && link.contains("here"), "{link}");
    }
}
