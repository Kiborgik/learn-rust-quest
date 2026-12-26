use super::{
    Role, Style, as_is, bad, bold, colored, cols, end_of, fold, good, may_break, plain, rows_of, soft, visible, you,
};
use crate::lex::{self, Kind};
use crate::world::Block;

const BROKEN: &str = "compile_fail";
const OUTPUT: &str = "output";
const CHANGES: &str = "diff";
const NOT_RUST: &[&str] = &[OUTPUT, "text", "console", "sh", "toml", "json", "sql", "yaml"];
const LAST_COLUMN: usize = 14;
const COLUMN_GAP: usize = 2;
const DEEPER: usize = 4;

pub fn print_blocks(blocks: &[Block], indent: usize) {
    let mut last: Option<&Block> = None;
    for block in blocks {
        let list_goes_on = matches!((last, block), (Some(Block::Item { .. }), Block::Item { .. }));
        if last.is_some() && !list_goes_on {
            out!();
        }
        may_break();
        print_block(block, indent);
        last = Some(block);
    }
}

fn print_block(block: &Block, indent: usize) {
    match block {
        Block::Heading { text, .. } => out!("{}{}", " ".repeat(indent), bold(text)),
        Block::Text(text) | Block::Quote(text) => say(indent, text, as_is),
        Block::Item { mark, text } => say_after(indent, &format!("{mark} "), soft, text, as_is),
        Block::Code { tag, body } => print_code(tag, body, indent),
        Block::Table(rows) => print_table(rows, indent),
    }
}

pub fn say(indent: usize, text: &str, style: Style) {
    hang(&Word::default(), &words(text, style), indent);
}

pub fn say_after(indent: usize, lead: &str, lead_style: Style, text: &str, style: Style) {
    hang(&Word::new(lead, lead_style), &words(text, style), indent);
}

#[derive(Default, Clone)]
struct Word {
    width: usize,
    shown: String,
}

impl Word {
    fn new(text: &str, style: Style) -> Word {
        Word { width: visible(text), shown: style(text.to_string()) }
    }

    fn push(&mut self, other: &Word) {
        self.width += other.width;
        self.shown += &other.shown;
    }

    fn padded(mut self, width: usize) -> Word {
        let gap = width.saturating_sub(self.width);
        self.push(&Word::new(&" ".repeat(gap), as_is));
        self
    }
}

fn words(text: &str, base: Style) -> Vec<Word> {
    if plain() {
        return text.replace("**", "").split_whitespace().map(|word| Word::new(word, as_is)).collect();
    }
    let (mut in_code, mut in_bold) = (false, false);
    let mut found = Vec::new();
    for raw in text.split_whitespace() {
        let mut word = Word::default();
        let mut piece = String::new();
        let mut chars = raw.chars().peekable();
        loop {
            let next = chars.next();
            let bold_mark = !in_code && next == Some('*') && chars.peek() == Some(&'*');
            if next == Some('`') || bold_mark || next.is_none() {
                let piece = std::mem::take(&mut piece);
                if !piece.is_empty() {
                    let shown = match (in_code, in_bold) {
                        (true, _) => you(&piece),
                        (_, true) => bold(base(piece.clone())),
                        _ => base(piece.clone()),
                    };
                    word.push(&Word { width: visible(&piece), shown });
                }
            }
            match next {
                None => break,
                Some('`') => in_code = !in_code,
                Some(_) if bold_mark => {
                    chars.next();
                    in_bold = !in_bold;
                }
                Some(c) => piece.push(c),
            }
        }
        found.push(word);
    }
    found
}

fn hang(lead: &Word, words: &[Word], indent: usize) {
    let hang = indent + lead.width;
    let room = cols().saturating_sub(hang + 1).max(10);
    let mut line = Word::default();
    let mut lead = Some(lead);
    let mut flush = |line: &Word| match lead.take() {
        Some(lead) => out!("{}{}{}", " ".repeat(indent), lead.shown, line.shown),
        None => out!("{}{}", " ".repeat(hang), line.shown),
    };
    let pieces = |word: &Word| -> Vec<Word> {
        let shown = if word.width > room { fold(&word.shown, room) } else { vec![word.shown.clone()] };
        shown.into_iter().map(|shown| Word { width: visible(&shown), shown }).collect()
    };
    for word in &words.iter().flat_map(pieces).collect::<Vec<_>>() {
        if line.width > 0 && line.width + 1 + word.width > room {
            flush(&line);
            line = Word::default();
        }
        if line.width > 0 {
            line.push(&Word::new(" ", as_is));
        }
        line.push(word);
    }
    flush(&line);
}

fn print_table(rows: &[Vec<String>], indent: usize) {
    let cell = |text: &str| {
        words(text, as_is).iter().enumerate().fold(Word::default(), |mut cell, (i, word)| {
            if i > 0 {
                cell.push(&Word::new(" ", as_is));
            }
            cell.push(word);
            cell
        })
    };
    let columns = rows.first().map_or(0, Vec::len).saturating_sub(1);
    let widest = |column: usize| rows.iter().filter_map(|r| r.get(column)).map(|c| cell(c).width).max().unwrap_or(0);
    let widths: Vec<usize> = (0..columns).map(|c| widest(c) + COLUMN_GAP).collect();
    if indent + widths.iter().sum::<usize>() + LAST_COLUMN > cols() {
        for (i, row) in rows.iter().enumerate() {
            say_after(indent, "• ", soft, &row.join(" · "), if i == 0 { |s| soft(s) } else { as_is });
        }
        return;
    }
    for (i, row) in rows.iter().enumerate() {
        let mut lead = Word::default();
        for (text, width) in row.iter().zip(&widths) {
            lead.push(&cell(text).padded(*width));
        }
        let last = row.last().map_or("", String::as_str);
        if i == 0 {
            lead.shown = soft(crate::ansi::strip(&lead.shown));
            hang(&lead, &[Word::new(&crate::ansi::strip(&cell(last).shown), soft)], indent);
        } else {
            hang(&lead, &words(last, as_is), indent);
        }
    }
}

fn print_code(tag: &str, body: &str, indent: usize) {
    let margin = " ".repeat(indent);
    let edge = match tag {
        _ if tag.contains(BROKEN) => bad("✘"),
        OUTPUT => good("▸"),
        _ => soft("│"),
    };
    if let Some((_, file)) = tag.split_once(' ') {
        out!("{margin}{}", soft(end_of(file, cols() - indent - 1)));
    }
    let is_plain = NOT_RUST.iter().any(|name| tag.starts_with(name));
    let room = cols().saturating_sub(indent + 2);
    let lines: Vec<String> = if tag.starts_with(CHANGES) {
        body.lines().map(change).collect()
    } else if is_plain {
        body.lines().map(String::from).collect()
    } else {
        code_rows(body, room)
    };
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    let rows = if tag == OUTPUT { rows_of(&lines, room) } else { lines.iter().map(|line| fold(line, room)).collect() };
    for (place, row) in rows.iter().flat_map(|rows| rows.iter().enumerate()) {
        let edge = if tag == OUTPUT && place > 0 { " " } else { &edge };
        out!("{margin}{edge} {row}");
    }
}

fn change(line: &str) -> String {
    let style: Style = match line.chars().next() {
        Some('+') => good,
        Some('-') => bad,
        Some('@') => soft,
        _ => as_is,
    };
    style(line.to_string())
}

fn in_roles(source: &str) -> Vec<Vec<(Role, String)>> {
    let mut lines = vec![vec![]];
    for (kind, token) in lex::tokens(source) {
        for (i, part) in token.split('\n').enumerate() {
            if i > 0 {
                lines.push(vec![]);
            }
            if let Some(line) = lines.last_mut()
                && !part.is_empty()
            {
                line.push((color(kind), part.to_string()));
            }
        }
    }
    lines
}

pub fn in_rows(source: &str, room: usize) -> Vec<Vec<(Role, String)>> {
    in_roles(source).iter().flat_map(|line| in_room(line, room)).collect()
}

fn in_room(line: &[(Role, String)], room: usize) -> Vec<Vec<(Role, String)>> {
    let is_space = |(_, text): &(Role, String)| text.trim().is_empty();
    let indent = line.first().filter(|part| is_space(part)).map_or(0, |(_, text)| text.len()) + DEEPER;
    let (mut rows, mut row, mut at) = (vec![], vec![], 0);
    for word in line.chunk_by(|a, b| !is_space(a) && !is_space(b) && b.1 != ".") {
        let wide: usize = word.iter().map(|(_, text)| visible(text)).sum();
        let is_over = at + wide > room && at > indent;
        if is_over {
            rows.push(std::mem::replace(&mut row, vec![(Role::Text, " ".repeat(indent))]));
            at = indent;
        }
        if !(is_over && is_space(&word[0])) {
            row.extend_from_slice(word);
            at += wide;
        }
    }
    rows.push(row);
    rows
}

fn styled(row: &[(Role, String)]) -> String {
    row.iter().map(|(role, text)| if *role == Role::Text { text.clone() } else { colored(*role, text) }).collect()
}

pub fn code_rows(source: &str, room: usize) -> Vec<String> {
    in_rows(source, room).iter().flat_map(|row| fold(&styled(row), room)).collect()
}

pub fn highlight(source: &str) -> Vec<String> {
    in_roles(source).iter().map(|row| styled(row)).collect()
}

fn color(kind: Kind) -> Role {
    match kind {
        Kind::Comment => Role::Soft,
        Kind::Text => Role::Good,
        Kind::Number | Kind::Lifetime => Role::Gold,
        Kind::Keyword => Role::Foe,
        Kind::Type => Role::You,
        Kind::Macro => Role::Link,
        Kind::Space | Kind::Name | Kind::Sign => Role::Text,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ansi;
    use crate::ui::capture;

    fn plain_words(text: &str) -> Vec<String> {
        words(text, as_is).iter().map(|w| ansi::strip(&w.shown)).collect()
    }

    #[test]
    fn marks_do_not_count_as_width() {
        let found = words("use `let`, **now**", as_is);
        assert_eq!(found.iter().map(|w| w.width).collect::<Vec<_>>(), [3, 4, 3]);
        assert_eq!(plain_words("use `let`, **now**"), ["use", "let,", "now"]);
    }

    #[test]
    fn stars_inside_code_stay() {
        assert_eq!(plain_words("`**x` `*y`"), ["**x", "*y"]);
    }

    #[test]
    fn long_code_goes_on_with_an_indent() {
        let rows = in_rows("    let a = first(one, two).next_one();\nb", 20);
        let texts: Vec<String> = rows.iter().map(|row| row.iter().map(|(_, text)| text.as_str()).collect()).collect();
        assert_eq!(texts, ["    let a = ", "        first(one, ", "        two)", "        .next_one();", "b"]);
    }

    #[test]
    fn a_wide_output_stays_readable() {
        let shown = |body: &str| capture(40, || print_code(OUTPUT, body, 0)).lines;
        let sentence = shown("a sentence that is much longer than the forty letters of this window");
        assert_eq!(sentence.iter().map(|line| line.matches('▸').count()).collect::<Vec<_>>(), [1, 0]);
        let picture = shown(&[&".#".repeat(30); 4].map(String::as_str).join("\n"));
        assert!(picture.len() == 4 && picture.iter().all(|line| visible(line) <= 40));
    }

    #[test]
    fn highlighting_keeps_every_line() {
        let source = "fn main() {\n    let s = r\"a\nb\";\n}";
        let lines: Vec<String> = highlight(source).iter().map(|l| ansi::strip(l)).collect();
        assert_eq!(lines.join("\n"), source);
    }
}
