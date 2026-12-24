use std::iter::Peekable;
use std::str::Lines;

#[derive(Debug, Clone, PartialEq)]
pub enum Block {
    Heading { level: usize, text: String },
    Text(String),
    Quote(String),
    Item { mark: String, text: String },
    Code { tag: String, body: String },
    Table(Vec<Vec<String>>),
}

#[derive(Clone, Copy, PartialEq)]
enum Shape {
    Blank,
    Fence,
    Heading,
    Quote,
    Row,
    Item,
    Plain,
}

type Source<'a> = Peekable<Lines<'a>>;

pub const FENCE: &str = "```";
const BULLET: &str = "•";

pub fn blocks(text: &str) -> Vec<Block> {
    let mut lines = text.lines().peekable();
    let mut out = Vec::new();
    while let Some(line) = lines.next() {
        let start = line.trim();
        out.push(match shape(line) {
            Shape::Blank => continue,
            Shape::Fence => {
                Block::Code { tag: start.trim_prefix(FENCE).trim().to_string(), body: fenced(&mut lines, indent(line)) }
            }
            Shape::Heading => {
                let (level, text) = heading(start).unwrap_or((1, start));
                Block::Heading { level, text: text.to_string() }
            }
            Shape::Quote => Block::Quote(joined(start, Shape::Quote, &mut lines)),
            Shape::Row => Block::Table(table(start, &mut lines)),
            Shape::Item => {
                let whole = joined(start, Shape::Plain, &mut lines);
                let (mark, text) = item(&whole).unwrap_or((BULLET, &whole));
                Block::Item { mark: mark.to_string(), text: text.to_string() }
            }
            Shape::Plain => Block::Text(joined(start, Shape::Plain, &mut lines)),
        });
    }
    out
}

fn shape(line: &str) -> Shape {
    let line = line.trim();
    match line.chars().next() {
        None => Shape::Blank,
        Some('>') => Shape::Quote,
        Some('|') => Shape::Row,
        Some(_) if line.starts_with(FENCE) => Shape::Fence,
        Some(_) if heading(line).is_some() => Shape::Heading,
        Some(_) if item(line).is_some() => Shape::Item,
        Some(_) => Shape::Plain,
    }
}

fn heading(line: &str) -> Option<(usize, &str)> {
    let text = line.trim_start_matches('#');
    let level = line.len() - text.len();
    (1..=3).contains(&level).then_some((level, text.strip_prefix(' ')?))
}

fn item(line: &str) -> Option<(&str, &str)> {
    if let Some(text) = line.strip_prefix("- ") {
        return Some((BULLET, text));
    }
    let (mark, text) = line.split_once(' ')?;
    let digits = mark.strip_suffix('.')?;
    (!digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())).then_some((mark, text))
}

fn indent(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

fn joined(start: &str, wanted: Shape, lines: &mut Source) -> String {
    let mut out = bare(start, wanted).to_string();
    while let Some(next) = lines.next_if(|l| shape(l) == wanted) {
        out.push(' ');
        out.push_str(bare(next, wanted));
    }
    out
}

fn bare(line: &str, shape: Shape) -> &str {
    let line = line.trim();
    if shape == Shape::Quote { line.trim_prefix('>').trim() } else { line }
}

fn fenced(lines: &mut Source, margin: usize) -> String {
    lines
        .take_while(|l| !l.trim().starts_with(FENCE))
        .map(|l| l.get(margin.min(indent(l))..).unwrap_or(l))
        .collect::<Vec<_>>()
        .join("\n")
}

fn table(first: &str, lines: &mut Source) -> Vec<Vec<String>> {
    let mut rows = vec![cells(first)];
    while let Some(line) = lines.next_if(|l| shape(l) == Shape::Row) {
        let row = cells(line);
        if !row.iter().all(|c| c.chars().all(|c| "-: ".contains(c))) {
            rows.push(row);
        }
    }
    rows
}

fn cells(line: &str) -> Vec<String> {
    line.trim()
        .trim_prefix('|')
        .trim_suffix('|')
        .replace(r"\|", "\u{1}")
        .split('|')
        .map(|c| c.trim().replace('\u{1}', "|"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(s: &str) -> Block {
        Block::Text(s.into())
    }

    #[test]
    fn paragraphs_join_their_lines() {
        assert_eq!(blocks("one\ntwo\n\nthree"), [text("one two"), text("three")]);
    }

    #[test]
    fn headings_and_quotes() {
        let got = blocks("# Title\n\n> a -> b\n> c\n\n## Task\n#[derive(Debug)] stays text");
        assert_eq!(
            got,
            [
                Block::Heading { level: 1, text: "Title".into() },
                Block::Quote("a -> b c".into()),
                Block::Heading { level: 2, text: "Task".into() },
                text("#[derive(Debug)] stays text"),
            ]
        );
    }

    #[test]
    fn items_keep_their_mark() {
        let got = blocks("- first\n  goes on\n2. second");
        let item = |mark: &str, text: &str| Block::Item { mark: mark.into(), text: text.into() };
        assert_eq!(got, [item(BULLET, "first goes on"), item("2.", "second")]);
    }

    #[test]
    fn code_keeps_its_shape() {
        let source = format!("- try\n\n  {FENCE}rust,no_run\n  if x {{\n      y()\n  }}\n  {FENCE}\nafter");
        let got = blocks(&source);
        assert_eq!(got[1], Block::Code { tag: "rust,no_run".into(), body: "if x {\n    y()\n}".into() });
        assert_eq!(got[2], text("after"));
    }

    #[test]
    fn tables_drop_the_ruler_and_keep_escaped_pipes() {
        let got = blocks("| a | b |\n|---|:-:|\n| `x\\|y` | 2 |");
        let row = |a: &str, b: &str| vec![a.to_string(), b.to_string()];
        assert_eq!(got, [Block::Table(vec![row("a", "b"), row("`x|y`", "2")])]);
    }
}
