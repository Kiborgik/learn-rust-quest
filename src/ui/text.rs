use super::skin::RESET;
use crate::ansi;

const LINK: &str = "\x1b]8;;";
const NO_LINK: &str = "\x1b]8;;\x1b\\";
const MORE: char = '…';
const PICTURE: usize = 3;
const MARKS: &str = " |_^-+~";

#[derive(Clone, Debug, Default, PartialEq)]
struct Letter {
    sign: char,
    style: String,
    link: String,
}

pub fn width_of(sign: char) -> usize {
    match u32::from(sign) {
        0 | 0x0300..=0x036F | 0x200B..=0x200F | 0xFE00..=0xFE0F => 0,
        0x1100..=0x115F
        | 0x2E80..=0xA4CF
        | 0xAC00..=0xD7A3
        | 0xF900..=0xFAFF
        | 0xFE30..=0xFE6F
        | 0xFF00..=0xFF60
        | 0xFFE0..=0xFFE6
        | 0x1F300..=0x1F64F
        | 0x1F680..=0x1FAFF
        | 0x20000..=0x3FFFD => 2,
        _ => 1,
    }
}

pub fn visible(text: &str) -> usize {
    ansi::strip(text).chars().map(width_of).sum()
}

pub fn fit(text: &str, width: usize) -> String {
    let text = cut(text, width);
    let gap = width.saturating_sub(visible(&text));
    text + &" ".repeat(gap)
}

pub fn end_of(text: &str, room: usize) -> String {
    let length = text.chars().count();
    if length <= room {
        text.to_string()
    } else {
        text.chars().skip(length + 1 - room).fold("…".into(), |end, sign| end + &sign.to_string())
    }
}

pub fn cut(text: &str, room: usize) -> String {
    if visible(text) <= room { text.to_string() } else { join(&shorten(letters(text), room)) }
}

pub fn fold(line: &str, room: usize) -> Vec<String> {
    folded(letters(line), room)
}

pub fn rows_of(lines: &[&str], room: usize) -> Vec<Vec<String>> {
    let is_solid = |line: &&&str| line.split(' ').any(|word| visible(word) > room);
    let is_picture = lines.iter().filter(is_solid).count() >= PICTURE;
    lines.iter().map(|line| if is_picture { vec![cut(line, room)] } else { fold(line, room) }).collect()
}

pub fn code_note(text: &str, room: usize) -> Vec<String> {
    let lines: Vec<Vec<Letter>> = text.lines().map(letters).collect();
    let mut shown = Vec::new();
    let mut shift = 0;
    for (i, line) in lines.iter().enumerate() {
        match gutter(line) {
            None => shown.extend(folded(line.clone(), room)),
            Some((bar, true)) => {
                let marks = lines[i + 1..].iter().take_while(|next| gutter(next).is_some_and(|(_, is_code)| !is_code));
                let start = marks.filter_map(|line| mark(line, bar)).min().unwrap_or(0);
                shift = if start > room * 2 / 3 { start - room / 3 } else { 0 };
                shown.push(join(&shorten(moved(line, bar, shift), room)));
            }
            Some((bar, false)) => shown.extend(marked(moved(line, bar, shift), bar, room)),
        }
    }
    shown
}

fn letters(line: &str) -> Vec<Letter> {
    let mut found = Vec::new();
    let mut now = Letter::default();
    for (is_code, piece) in ansi::parts(line) {
        match is_code {
            true if piece == RESET => now.style.clear(),
            true if piece == NO_LINK => now.link.clear(),
            true if piece.starts_with(LINK) => now.link = piece.to_string(),
            true => now.style += piece,
            false => found.extend(piece.chars().map(|sign| Letter { sign, ..now.clone() })),
        }
    }
    found
}

fn join(letters: &[Letter]) -> String {
    let mut line = String::new();
    for run in letters.chunk_by(|a, b| a.style == b.style && a.link == b.link) {
        let text: String = run.iter().map(|letter| letter.sign).collect();
        let Letter { style, link, .. } = &run[0];
        let text = if style.is_empty() { text } else { format!("{style}{text}{RESET}") };
        line += &if link.is_empty() { text } else { format!("{link}{text}{NO_LINK}") };
    }
    line
}

fn fitting(letters: &[Letter], room: usize) -> usize {
    let mut used = 0;
    let fits = |letter: &&Letter| {
        used += width_of(letter.sign);
        used <= room
    };
    letters.iter().take_while(fits).count()
}

fn shorten(mut letters: Vec<Letter>, room: usize) -> Vec<Letter> {
    if fitting(&letters, room) < letters.len() {
        letters.truncate(fitting(&letters, room.saturating_sub(1)));
        let last = letters.last().cloned().unwrap_or_default();
        letters.push(Letter { sign: MORE, ..last });
    }
    letters
}

fn spaces(count: usize) -> Vec<Letter> {
    vec![Letter { sign: ' ', ..Letter::default() }; count]
}

fn folded(mut rest: Vec<Letter>, room: usize) -> Vec<String> {
    let indent = rest.iter().take_while(|letter| letter.sign == ' ').count().min(room / 2);
    let mut lines = Vec::new();
    loop {
        let fits = fitting(&rest, room);
        if fits == rest.len() || fits == 0 {
            lines.push(join(&rest));
            return lines;
        }
        let gap = rest[..=fits].iter().rposition(|letter| letter.sign == ' ');
        let gap = gap.filter(|at| {
            let word = rest[at + 1..].iter().take_while(|letter| letter.sign != ' ').count();
            *at > indent && word <= room - indent
        });
        let next = rest.split_off(gap.map_or(fits, |at| at + 1));
        lines.push(join(&rest[..gap.unwrap_or(fits)]));
        rest = [spaces(indent), next].concat();
    }
}

fn gutter(line: &[Letter]) -> Option<(usize, bool)> {
    let bar = line.iter().position(|letter| letter.sign != ' ' && !letter.sign.is_ascii_digit())?;
    let has_number = line[..bar].iter().any(|letter| letter.sign.is_ascii_digit());
    let is_bar = line[bar].sign == '|' || (has_number && "+-~".contains(line[bar].sign));
    let is_free = line.get(bar + 1).is_none_or(|letter| letter.sign == ' ');
    (is_bar && is_free && bar > 0).then_some((bar, has_number))
}

fn mark(line: &[Letter], bar: usize) -> Option<usize> {
    let after = line.iter().skip(bar + 1).position(|letter| "^-+~".contains(letter.sign))?;
    Some(bar + 1 + after)
}

fn moved(line: &[Letter], bar: usize, shift: usize) -> Vec<Letter> {
    let start = bar + 2;
    match line.get(start + shift + 1..).filter(|_| shift > 0) {
        Some(rest) => [&line[..start], &[Letter { sign: MORE, ..Letter::default() }], rest].concat(),
        None => line.to_vec(),
    }
}

fn marked(line: Vec<Letter>, bar: usize, room: usize) -> Vec<String> {
    let fits = fitting(&line, room);
    if fits == line.len() {
        return vec![join(&line)];
    }
    let start = mark(&line, bar).unwrap_or(bar + 2);
    let words = line.iter().skip(start).position(|letter| !MARKS.contains(letter.sign)).map(|at| start + at);
    let (marks, words) = line.split_at(words.unwrap_or(line.len()));
    let edge = [&line[..=bar], &spaces(start - bar - 1)].concat();
    let under = folded(words.to_vec(), room.saturating_sub(start).max(room / 3));
    let under = under.iter().filter(|words| !words.is_empty()).map(|words| join(&edge) + words);
    [join(&marks[..marks.len().min(fits)])].into_iter().chain(under).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(lines: Vec<String>) -> Vec<String> {
        lines.iter().map(|line| ansi::strip(line)).collect()
    }

    #[test]
    fn fitting_counts_what_the_eye_sees() {
        let bright = "\x1b[31mhello world\x1b[0m";
        assert_eq!((visible(bright), visible("🦀 é")), (11, 4));
        assert_eq!(fit(bright, 8), "\x1b[31mhello w…\x1b[0m");
        assert_eq!(fit("ab", 4), "ab  ");
        assert_eq!(visible(&fit("🦀🦀🦀", 4)), 4);
    }

    #[test]
    fn a_cut_link_is_closed() {
        let link = format!("{LINK}file:///a.rs\x1b\\exercises{NO_LINK}");
        assert_eq!(cut(&link, 4), format!("{LINK}file:///a.rs\x1b\\exe…{NO_LINK}"));
        assert_eq!(cut(&link, 20), link);
    }

    #[test]
    fn long_lines_fold_at_a_space() {
        let folds = |line: &str, room| plain(fold(line, room));
        assert_eq!(folds("  one two three", 9), ["  one two", "  three"]);
        assert_eq!(folds("abcdefgh", 3), ["abc", "def", "gh"]);
        assert_eq!(folds("at exercises/a.rs:4:1", 20), ["at", "exercises/a.rs:4:1"]);
        assert_eq!(folds("at exercises/a.rs:4:1", 8), ["at exerc", "ises/a.r", "s:4:1"]);
        let bright = ["\x1b[1m\x1b[31mred\x1b[0m", "\x1b[1m\x1b[31mblue\x1b[0m"];
        assert_eq!(fold("\x1b[1m\x1b[31mred blue\x1b[0m", 4), bright);
        assert_eq!(folds("", 5), [""]);
    }

    #[test]
    fn a_long_label_goes_under_its_marks() {
        let note = "error: mismatched types\n --> a.rs:4:9\n  |\n4 |     level = level.trim().parse();\n  |             ^^^^^^^^^^^^^^^^^^^^ expected a, found b";
        assert_eq!(
            plain(code_note(note, 30)),
            [
                "error: mismatched types",
                " --> a.rs:4:9",
                "  |",
                "4 |     level = level.trim().…",
                "  |             ^^^^^^^^^^^^^^",
                "  |             expected a,",
                "  |             found b",
            ]
        );
        assert_eq!(plain(code_note(note, 90)).join("\n"), note);
    }

    #[test]
    fn a_mark_far_away_moves_into_view() {
        let code = format!("7 | {}wrong();", "a ".repeat(30));
        let marks = format!("  | {}^^^^^ here", " ".repeat(60));
        let shown = plain(code_note(&format!("{code}\n{marks}"), 40));
        let place = |sign: &str| shown.iter().find_map(|line| line.find(sign));
        assert!(shown.iter().all(|line| visible(line) <= 40), "{shown:?}");
        assert_eq!(place("wrong"), place("^^^^^"), "{shown:?}");
    }
}
