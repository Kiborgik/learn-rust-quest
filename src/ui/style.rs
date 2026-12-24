use super::plain;
use std::fmt::Display;

pub type Style = fn(String) -> String;

pub fn paint(code: &str, s: impl Display) -> String {
    if plain() { s.to_string() } else { format!("\x1b[{code}m{s}\x1b[0m") }
}

pub fn bold(s: impl Display) -> String {
    paint("1", s)
}
pub fn dim(s: impl Display) -> String {
    paint("2", s)
}
pub fn red(s: impl Display) -> String {
    paint("31", s)
}
pub fn green(s: impl Display) -> String {
    paint("32", s)
}
pub fn yellow(s: impl Display) -> String {
    paint("33", s)
}
pub fn blue(s: impl Display) -> String {
    paint("34", s)
}
pub fn magenta(s: impl Display) -> String {
    paint("35", s)
}
pub fn cyan(s: impl Display) -> String {
    paint("36", s)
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
        print!("\x1b]0;{text}\x07");
    }
}

pub fn show(s: &str) -> String {
    if plain() { crate::ansi::strip(s) } else { s.to_string() }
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
