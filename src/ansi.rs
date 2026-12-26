const ESCAPE: char = '\u{1b}';
const BELL: &str = "\x07";
const STRING_END: &str = "\x1b\\";

pub fn parts(text: &str) -> Vec<(bool, &str)> {
    let mut found = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find(ESCAPE) {
        let (before, code) = rest.split_at(start);
        let (code, after) = code.split_at(length_of(code));
        found.extend([(false, before), (true, code)]);
        rest = after;
    }
    found.push((false, rest));
    found.retain(|(_, piece)| !piece.is_empty());
    found
}

fn length_of(code: &str) -> usize {
    let body = &code[ESCAPE.len_utf8()..];
    let end = |mark: &str| body.find(mark).map(|at| at + mark.len());
    let length = match body.chars().next() {
        Some('[') => body.find(|c: char| c.is_ascii_alphabetic()).map(|at| at + 1),
        Some(']') => end(BELL).into_iter().chain(end(STRING_END)).min(),
        first => Some(first.map_or(0, char::len_utf8)),
    };
    ESCAPE.len_utf8() + length.unwrap_or(body.len())
}

pub fn strip(text: &str) -> String {
    parts(text).into_iter().filter(|(is_code, _)| !is_code).map(|(_, piece)| piece).collect()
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
