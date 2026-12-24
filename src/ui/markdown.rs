use super::{Style, as_is, blue, bold, cols, cyan, dim, green, magenta, plain, red, yellow};
use crate::lex::{self, Kind};
use crate::world::Block;

const BROKEN: &str = "compile_fail";
const OUTPUT: &str = "output";
const CHANGES: &str = "diff";
const NOT_RUST: &[&str] = &[OUTPUT, "text", "console", "sh", "toml", "json", "sql", "yaml"];
const COLUMN_GAP: usize = 2;

pub fn print_blocks(blocks: &[Block], indent: usize) {
    let mut last: Option<&Block> = None;
    for block in blocks {
        let list_goes_on = matches!((last, block), (Some(Block::Item { .. }), Block::Item { .. }));
        if last.is_some() && !list_goes_on {
            println!();
        }
        print_block(block, indent);
        last = Some(block);
    }
}

fn print_block(block: &Block, indent: usize) {
    match block {
        Block::Heading { text, .. } => println!("{}{}", " ".repeat(indent), bold(text)),
        Block::Text(text) | Block::Quote(text) => say(indent, text, as_is),
        Block::Item { mark, text } => say_after(indent, &format!("{mark} "), dim, text, as_is),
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
        Word { width: text.chars().count(), shown: style(text.to_string()) }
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
                let style: Style = if in_code {
                    cyan
                } else if in_bold {
                    bold
                } else {
                    base
                };
                if !piece.is_empty() {
                    word.push(&Word::new(&std::mem::take(&mut piece), style));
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
        Some(lead) => println!("{}{}{}", " ".repeat(indent), lead.shown, line.shown),
        None => println!("{}{}", " ".repeat(hang), line.shown),
    };
    for word in words {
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
    for (i, row) in rows.iter().enumerate() {
        let mut lead = Word::default();
        for (text, width) in row.iter().zip(&widths) {
            lead.push(&cell(text).padded(*width));
        }
        let last = row.last().map_or("", String::as_str);
        if i == 0 {
            lead.shown = dim(crate::ansi::strip(&lead.shown));
            println!("{}{}{}", " ".repeat(indent), lead.shown, dim(crate::ansi::strip(&cell(last).shown)));
        } else {
            hang(&lead, &words(last, as_is), indent);
        }
    }
}

fn print_code(tag: &str, body: &str, indent: usize) {
    let margin = " ".repeat(indent);
    let edge = match tag {
        _ if tag.contains(BROKEN) => red("✘"),
        OUTPUT => green("▸"),
        _ => dim("│"),
    };
    if let Some((_, file)) = tag.split_once(' ') {
        println!("{margin}{}", dim(file));
    }
    let is_plain = NOT_RUST.iter().any(|name| tag.starts_with(name));
    let lines = if tag.starts_with(CHANGES) {
        body.lines().map(change).collect()
    } else if is_plain {
        body.lines().map(String::from).collect()
    } else {
        highlight(body)
    };
    for line in lines {
        println!("{margin}{edge} {line}");
    }
}

fn change(line: &str) -> String {
    let style: Style = match line.chars().next() {
        Some('+') => green,
        Some('-') => red,
        Some('@') => dim,
        _ => as_is,
    };
    style(line.to_string())
}

fn highlight(source: &str) -> Vec<String> {
    let mut lines = vec![String::new()];
    for (kind, token) in lex::tokens(source) {
        for (i, part) in token.split('\n').enumerate() {
            if i > 0 {
                lines.push(String::new());
            }
            if let Some(line) = lines.last_mut()
                && !part.is_empty()
            {
                *line += &color(kind)(part.to_string());
            }
        }
    }
    lines
}

fn color(kind: Kind) -> Style {
    match kind {
        Kind::Comment => dim,
        Kind::Text => green,
        Kind::Number | Kind::Lifetime => yellow,
        Kind::Keyword => magenta,
        Kind::Type => cyan,
        Kind::Macro => blue,
        Kind::Space | Kind::Name | Kind::Sign => as_is,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ansi;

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
    fn highlighting_keeps_every_line() {
        let source = "fn main() {\n    let s = r\"a\nb\";\n}";
        let lines: Vec<String> = highlight(source).iter().map(|l| ansi::strip(l)).collect();
        assert_eq!(lines.join("\n"), source);
    }
}
