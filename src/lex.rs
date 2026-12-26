#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    Space,
    Comment,
    Text,
    Number,
    Lifetime,
    Keyword,
    Type,
    Macro,
    Name,
    Sign,
}

const KEYWORDS: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern", "false", "fn",
    "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "self", "Self",
    "static", "struct", "super", "trait", "true", "type", "unsafe", "use", "where", "while",
];

pub fn tokens(code: &str) -> Vec<(Kind, &str)> {
    let mut found = Vec::new();
    let mut rest = code;
    while let Some(first) = rest.chars().next() {
        let (kind, length) = next(rest, first);
        let (token, tail) = rest.split_at(length);
        found.push((kind, token));
        rest = tail;
    }
    found
}

#[derive(Clone, Debug, PartialEq)]
pub struct Item<'a> {
    pub name: String,
    pub text: &'a str,
}

const INSIDE: &str = " > ";
const NAMED: &[&str] = &["fn", "struct", "enum", "trait", "type", "const", "static", "mod", "union", "macro_rules!"];

pub fn items(code: &str) -> Vec<Item<'_>> {
    let tokens = tokens(code);
    let (mut depth, mut start, mut at, mut first) = (0, 0, 0, 0);
    let mut found = Vec::new();
    for (i, (_, token)) in tokens.iter().enumerate() {
        at += token.len();
        match *token {
            "{" | "(" | "[" => depth += 1,
            "}" | ")" | "]" => depth -= 1,
            _ => {}
        }
        let is_end = depth == 0 && matches!(*token, "}" | ";");
        let goes_on =
            tokens[i + 1..].iter().find(|(kind, _)| *kind != Kind::Space).is_some_and(|(_, next)| *next == ";");
        if is_end && !goes_on {
            found.push(Item { name: name_of(&tokens[first..=i]), text: code[start..at].trim_matches('\n') });
            (start, first) = (at, i + 1);
        }
    }
    found
}

fn name_of(tokens: &[(Kind, &str)]) -> String {
    let words: Vec<(Kind, &str)> =
        tokens.iter().filter(|(kind, _)| !matches!(kind, Kind::Space | Kind::Comment)).copied().collect();
    let is_named = |pair: &[(Kind, &str)]| NAMED.contains(&pair[0].1) && matches!(pair[1].0, Kind::Name | Kind::Type);
    let is_impl = |(kind, word): &(Kind, &str)| *kind == Kind::Keyword && *word == "impl";
    match (words.windows(2).position(is_named), words.iter().position(is_impl)) {
        (Some(at), start) if start.is_none_or(|start| at < start) => format!("{} {}", words[at].1, words[at + 1].1),
        (_, Some(at)) => {
            let header = words[at..].iter().take_while(|(_, word)| *word != "{");
            let names = header.filter(|(kind, word)| matches!(kind, Kind::Type | Kind::Name) || *word == "for");
            format!("impl {}", names.map(|(_, word)| *word).collect::<Vec<_>>().join(" "))
        }
        _ => words.iter().map(|(_, word)| *word).collect(),
    }
}

pub fn find<'a>(code: &'a str, path: &str) -> Option<&'a str> {
    let named =
        |code: &'a str, name: &str| items(code).into_iter().find(|item| item.name == name).map(|item| item.text);
    path.split(INSIDE).enumerate().try_fold(code, |outer, (depth, name)| {
        let code = if depth == 0 { outer } else { outer.split_once('{')?.1.rsplit_once('}')?.0 };
        named(code, name)
    })
}

pub fn size(code: &str) -> usize {
    let is_word = |kind: Kind| !matches!(kind, Kind::Space | Kind::Comment | Kind::Sign);
    tokens(code).into_iter().filter(|(kind, _)| is_word(*kind)).count()
}

pub fn count(code: &str, pattern: &str) -> u32 {
    let parts: Vec<&str> = pattern.split('*').map(str::trim).collect();
    let end_of_match =
        |line: &str| parts.iter().try_fold(0, |from, part| Some(from + find_word(&line[from..], part)? + part.len()));
    let mut found = 0;
    for line in without_words(code).lines() {
        let mut rest = line;
        while let Some(end) = end_of_match(rest) {
            found += 1;
            rest = &rest[end..];
        }
    }
    found
}

fn without_words(code: &str) -> String {
    let keep = |(kind, token): (Kind, &str)| match kind {
        Kind::Comment | Kind::Text => "\n".repeat(token.matches('\n').count()),
        _ => token.to_string(),
    };
    tokens(code).into_iter().map(keep).collect()
}

fn find_word(text: &str, word: &str) -> Option<usize> {
    let joined = |a: Option<char>, b: Option<char>| a.is_some_and(in_word) && b.is_some_and(in_word);
    text.match_indices(word).map(|(at, _)| at).find(|&at| {
        !joined(text[..at].chars().next_back(), word.chars().next())
            && !joined(word.chars().next_back(), text[at + word.len()..].chars().next())
    })
}

fn next(rest: &str, first: char) -> (Kind, usize) {
    if first.is_whitespace() {
        return (Kind::Space, run(rest, char::is_whitespace));
    }
    if rest.starts_with("//") {
        return (Kind::Comment, rest.find('\n').unwrap_or(rest.len()));
    }
    if rest.starts_with("/*") {
        return (Kind::Comment, rest.find("*/").map_or(rest.len(), |at| at + 2));
    }
    if let Some(length) = text_literal(rest) {
        return (Kind::Text, length);
    }
    match first {
        '\'' => quote(rest),
        '0'..='9' => (Kind::Number, number(rest)),
        _ if in_word(first) => word(rest, first),
        _ => (Kind::Sign, first.len_utf8()),
    }
}

fn in_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn run(text: &str, wanted: impl Fn(char) -> bool) -> usize {
    text.find(|c| !wanted(c)).unwrap_or(text.len())
}

fn word(rest: &str, first: char) -> (Kind, usize) {
    let length = run(rest, in_word);
    let after = &rest[length..];
    if KEYWORDS.contains(&&rest[..length]) {
        (Kind::Keyword, length)
    } else if after.starts_with('!') && !after.starts_with("!=") {
        (Kind::Macro, length + 1)
    } else if first.is_uppercase() {
        (Kind::Type, length)
    } else {
        (Kind::Name, length)
    }
}

fn number(rest: &str) -> usize {
    let whole = run(rest, in_word);
    let fraction = rest[whole..].strip_prefix('.').map_or(0, |tail| run(tail, |c| c.is_ascii_digit()));
    if fraction == 0 { whole } else { whole + 1 + run(&rest[whole + 1..], in_word) }
}

fn quote(rest: &str) -> (Kind, usize) {
    let mut chars = rest.char_indices().skip(1);
    match (chars.next(), chars.next()) {
        (Some((_, '\\')), Some((at, escaped))) => {
            let body = at + escaped.len_utf8();
            (Kind::Text, rest[body..].find('\'').map_or(rest.len(), |end| body + end + 1))
        }
        (Some(_), Some((end, '\''))) => (Kind::Text, end + 1),
        _ => (Kind::Lifetime, 1 + run(&rest[1..], in_word)),
    }
}

fn text_literal(rest: &str) -> Option<usize> {
    let prefix = run(rest, |c| matches!(c, 'b' | 'c' | 'r'));
    let raw = rest[..prefix].ends_with('r');
    let hashes = run(&rest[prefix..], |c| c == '#');
    let body = prefix + hashes + 1;
    if prefix > 2 || (hashes > 0 && !raw) || !rest[prefix + hashes..].starts_with('"') {
        return None;
    }
    if raw {
        let end = format!("\"{}", "#".repeat(hashes));
        return Some(rest[body..].find(&end).map_or(rest.len(), |at| body + at + end.len()));
    }
    let mut escaped = false;
    let closes = |c: char| {
        let closing = c == '"' && !escaped;
        escaped = c == '\\' && !escaped;
        closing
    };
    Some(rest[body..].find(closes).map_or(rest.len(), |at| body + at + 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(code: &str) -> Vec<(Kind, &str)> {
        tokens(code).into_iter().filter(|(kind, _)| *kind != Kind::Space).collect()
    }

    #[test]
    fn finds_every_item_with_its_name() {
        let code = "use std::fmt;\n\n#[derive(Debug)]\nstruct Gem(u32);\n\nimpl<T: Copy> fmt::Display for Gem {\n    fn fmt(&self) { ; }\n}\n\npub const fn cut(a: impl Fn(u8), b: [u8; 2]) -> u8 {\n    1\n}\n\nconst X: u32 = { 1 };\n";
        let names: Vec<String> = items(code).into_iter().map(|item| item.name).collect();
        assert_eq!(names, ["usestd::fmt;", "struct Gem", "impl T Copy fmt Display for Gem", "fn cut", "const X"]);
        assert_eq!(items(code)[1].text, "#[derive(Debug)]\nstruct Gem(u32);");
    }

    #[test]
    fn tells_tokens_apart() {
        assert_eq!(
            kinds("let x: Vec<&'a str> = vec![1.5, 0..9];"),
            [
                (Kind::Keyword, "let"),
                (Kind::Name, "x"),
                (Kind::Sign, ":"),
                (Kind::Type, "Vec"),
                (Kind::Sign, "<"),
                (Kind::Sign, "&"),
                (Kind::Lifetime, "'a"),
                (Kind::Name, "str"),
                (Kind::Sign, ">"),
                (Kind::Sign, "="),
                (Kind::Macro, "vec!"),
                (Kind::Sign, "["),
                (Kind::Number, "1.5"),
                (Kind::Sign, ","),
                (Kind::Number, "0"),
                (Kind::Sign, "."),
                (Kind::Sign, "."),
                (Kind::Number, "9"),
                (Kind::Sign, "]"),
                (Kind::Sign, ";"),
            ]
        );
    }

    #[test]
    fn finds_an_item_inside_of_another_one() {
        let code = "macro_rules! out {\n    () => {};\n}\n\nfn cut() {}\n\nimpl Gem {\n    pub fn new() {}\n\n    #[test]\n    fn cut(self) {\n        let a = { 1 };\n    }\n}\n";
        assert_eq!(find(code, "macro_rules! out"), Some("macro_rules! out {\n    () => {};\n}"));
        assert_eq!(
            find(code, "impl Gem > fn cut"),
            Some("    #[test]\n    fn cut(self) {\n        let a = { 1 };\n    }")
        );
        assert_eq!((find(code, "impl Gem > fn new"), find(code, "fn new")), (Some("    pub fn new() {}"), None));
    }

    #[test]
    fn text_literals_are_one_token() {
        for literal in [r#""a \" b""#, r##"r#"a " b"#"##, r"'\''", "'x'", r"'\u{1F980}'", r#"b"bytes""#] {
            assert_eq!(kinds(literal), [(Kind::Text, literal)]);
        }
    }

    #[test]
    fn nothing_is_lost() {
        let code = include_str!("lex.rs");
        assert_eq!(tokens(code).into_iter().map(|(_, token)| token).collect::<String>(), code);
    }

    #[test]
    fn counts_words_in_code_only() {
        let code = "a.clone(); b.clone().clone();\nlet s = \".clone()\";\nfor x in y {}\nimpl A for B {}\nformat!()";
        assert_eq!(count(code, ".clone()"), 3);
        assert_eq!(count(code, "for * in"), 1);
        assert_eq!(count(code, "for"), 2);
    }
}
