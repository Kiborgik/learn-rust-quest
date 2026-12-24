const ESCAPE: char = '\u{1b}';
const BELL: char = '\u{7}';

pub fn strip(text: &str) -> String {
    let mut plain = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c != ESCAPE {
            plain.push(c);
            continue;
        }
        match chars.next() {
            Some('[') => {
                chars.by_ref().find(char::is_ascii_alphabetic);
            }
            Some(']') => {
                while let Some(c) = chars.next() {
                    if c == BELL || (c == ESCAPE && chars.next_if_eq(&'\\').is_some()) {
                        break;
                    }
                }
            }
            _ => {}
        }
    }
    plain
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drops_colors_and_links() {
        let link = "\u{1b}]8;;file:///a.rs\u{1b}\\a.rs\u{1b}]8;;\u{1b}\\";
        assert_eq!(strip(&format!("\u{1b}[1;31merror\u{1b}[0m: {link} ok")), "error: a.rs ok");
        assert_eq!(strip("plain"), "plain");
    }
}
