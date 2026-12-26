use super::blocks::{Block, blocks};

#[derive(Debug, Default)]
pub struct Part {
    pub chapter: String,
    pub name: String,
    pub blocks: Vec<Block>,
}

pub fn parts(text: &str) -> Vec<Part> {
    let mut parts: Vec<Part> = Vec::new();
    for block in blocks(text) {
        let chapter = || parts.last().map(|part| part.chapter.clone()).unwrap_or_default();
        match block {
            Block::Heading { level: 3, text } => parts.push(Part { chapter: chapter(), name: text, blocks: vec![] }),
            Block::Heading { text, .. } => parts.push(Part { chapter: text, ..Part::default() }),
            other if parts.is_empty() => parts.push(Part { blocks: vec![other], ..Part::default() }),
            other => parts.last_mut().expect("there is a part").blocks.push(other),
        }
    }
    parts
}

pub fn hex(text: &str) -> Option<[u8; 3]> {
    let digits = text.strip_prefix('#').filter(|digits| digits.len() == 6)?;
    let part = |i: usize| u8::from_str_radix(&digits[i..i + 2], 16).ok();
    Some([part(0)?, part(2)?, part(4)?])
}

impl Part {
    pub fn rows(&self) -> impl Iterator<Item = &[String]> {
        let tables =
            self.blocks.iter().filter_map(|block| if let Block::Table(rows) = block { Some(rows) } else { None });
        tables.flat_map(|rows| &rows[1..]).map(Vec::as_slice)
    }

    pub fn codes(&self) -> impl Iterator<Item = &str> {
        self.blocks
            .iter()
            .filter_map(|block| if let Block::Code { body, .. } = block { Some(body.as_str()) } else { None })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_belong_to_their_chapter() {
        let found = parts("# Top\nhello\n## Hats\n| A | B |\n|---|---|\n| 1 | 2 |\n### crown\n```text\n/^\\\n```\n");
        let names: Vec<_> = found.iter().map(|part| (part.chapter.as_str(), part.name.as_str())).collect();
        assert_eq!(names, [("Top", ""), ("Hats", ""), ("Hats", "crown")]);
        assert_eq!(found[1].rows().collect::<Vec<_>>(), [["1", "2"]]);
        assert_eq!(found[2].codes().collect::<Vec<_>>(), ["/^\\"]);
    }
}
