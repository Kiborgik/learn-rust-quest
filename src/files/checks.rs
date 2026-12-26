use crate::lex;

const STATEMENTS: &[&str] =
    &["let", "for", "while", "if", "match", "loop", "unsafe", "fn", "struct", "impl", "use", "const", "static", "{"];
const BOSS_HP: &str = "HP: ";
const PATTERN: &str = "matches!";
const ONLY_IN_TESTS: &str = "#[cfg(test)]";
const MODULE: &str = "mod tests {";
const EMPTY_PROGRAM: &str = "fn main() {}\n";
const TAB: usize = 4;
const WIDEST: usize = 120;

pub fn own_code(text: &str) -> &str {
    let own = text.split(MODULE).next().unwrap_or(text);
    own.trim_end().strip_suffix(ONLY_IN_TESTS).unwrap_or(own)
}

pub fn without_code(text: &str) -> String {
    match &text[own_code(text).len()..] {
        "" => EMPTY_PROGRAM.to_string(),
        tests => tests.to_string(),
    }
}

pub fn test_module(checks: &str) -> String {
    format!("{ONLY_IN_TESTS}\n{MODULE}\n{}}}\n", shift(&format!("use super::*;\n\n{}", tests(checks, 2 * TAB)), TAB))
}

pub fn test_file(checks: &str) -> String {
    tests(checks, TAB)
}

fn tests(checks: &str, margin: usize) -> String {
    let mut parts: Vec<String> = Vec::new();
    let mut marks: Vec<&str> = Vec::new();
    let mut rest = checks.trim();
    while !rest.is_empty() {
        let (line, after) = rest.split_once('\n').unwrap_or((rest, ""));
        if line.starts_with("#[") {
            marks.push(line);
            rest = after;
        } else if line.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
            let (body, next) = after.split_at(body_length(after));
            parts.push(test(&std::mem::take(&mut marks), line, body, margin));
            rest = next.trim_start_matches('\n');
        } else {
            let (item, next) = rest.split_at(chunk_length(rest));
            let marked: String = marks.drain(..).map(|mark| format!("{mark}\n")).collect();
            parts.push(format!("{marked}{item}"));
            rest = next.trim_start_matches('\n');
        }
    }
    group(&parts)
}

fn group(parts: &[String]) -> String {
    let mut text = String::new();
    for (i, part) in parts.iter().enumerate() {
        text += part.trim_end();
        let both_short = |next: &String| !part.trim_end().contains('\n') && !next.trim_end().contains('\n');
        text += if parts.get(i + 1).is_some_and(|next| !both_short(next)) { "\n\n" } else { "\n" };
    }
    text
}

fn test(marks: &[&str], name: &str, body: &str, margin: usize) -> String {
    let own_runner = marks.iter().any(|mark| mark.contains("::test"));
    let mut text = if own_runner { String::new() } else { "#[test]\n".to_string() };
    for mark in marks {
        text += &format!("{mark}\n");
    }
    text += &format!("{}fn {name}() {{\n", if own_runner { "async " } else { "" });
    let mut rest = body;
    while !rest.trim().is_empty() {
        let (chunk, next) = rest.split_at(chunk_length(rest));
        text += &shift(&statement(&unshift(chunk), margin), TAB);
        rest = next;
        if rest.starts_with("\n\n") && !rest.trim().is_empty() {
            text += "\n";
        }
        rest = rest.trim_start_matches('\n');
    }
    text + "}\n"
}

fn statement(chunk: &str, margin: usize) -> String {
    let text = chunk.trim();
    if let Some(left) = text.strip_prefix(BOSS_HP) {
        let check = "println!(\"HP {left}\");\nassert!(left == 0, \"The boss still stands.\");";
        return format!("let left = {left};\n{check}");
    }
    let first = text.split(|c: char| c.is_whitespace() || c == '(').next().unwrap_or_default();
    if text.ends_with(';') || STATEMENTS.contains(&first) {
        return text.to_string();
    }
    if let Some(inside) = text.strip_prefix(PATTERN)
        && outside_brackets(inside).next().is_none()
    {
        return format!("std::assert_{PATTERN}{inside};");
    }
    for (sign, name) in [(" == ", "assert_eq"), (" != ", "assert_ne")] {
        if let Some((left, right)) = split_top(text, sign) {
            return call(name, &[left, right], margin);
        }
    }
    call("assert", &[text], margin)
}

fn call(name: &str, values: &[&str], margin: usize) -> String {
    let short = format!("{name}!({});", values.join(", "));
    if !short.contains('\n') && short.len() + margin <= WIDEST {
        return short;
    }
    let lines: String = values.iter().map(|value| shift(&format!("{value},"), TAB)).collect();
    format!("{name}!(\n{lines});")
}

fn body_length(text: &str) -> usize {
    let mut length = 0;
    for line in text.split_inclusive('\n') {
        if !line.trim().is_empty() && !line.starts_with(' ') {
            break;
        }
        length += line.len();
    }
    length
}

fn outside_brackets(text: &str) -> impl Iterator<Item = (usize, lex::Kind, &str)> {
    let (mut depth, mut end) = (0, 0);
    lex::tokens(text).into_iter().filter_map(move |(kind, token)| {
        let at = end;
        end += token.len();
        match token {
            "(" | "[" | "{" => depth += 1,
            ")" | "]" | "}" => depth -= 1,
            _ if depth == 0 => return Some((at, kind, token)),
            _ => {}
        }
        None
    })
}

fn chunk_length(text: &str) -> usize {
    let ends_here = |(at, kind, token): &(usize, lex::Kind, &str)| {
        let is_break = *kind == lex::Kind::Space && token.contains('\n') && *at > 0;
        is_break && !text[at + token.len()..].starts_with('.')
    };
    outside_brackets(text).find(ends_here).map_or(text.len(), |(at, ..)| at)
}

fn split_top<'a>(text: &'a str, sign: &str) -> Option<(&'a str, &'a str)> {
    let (at, ..) = outside_brackets(text).find(|(at, ..)| text[*at..].starts_with(sign))?;
    Some((&text[..at], &text[at + sign.len()..]))
}

fn shift(text: &str, by: usize) -> String {
    let margin = " ".repeat(by);
    let mut shifted = String::new();
    for (kind, token) in lex::tokens(text.strip_suffix('\n').unwrap_or(text)) {
        for (i, line) in token.split('\n').enumerate() {
            shifted += if i > 0 { "\n" } else { "" };
            let starts_a_line = shifted.is_empty() || shifted.ends_with('\n');
            let inside_a_text = kind == lex::Kind::Text && i > 0;
            if starts_a_line && !inside_a_text && !line.is_empty() {
                shifted += &margin;
            }
            shifted += line;
        }
    }
    shifted + "\n"
}

fn unshift(text: &str) -> String {
    let filled = text.lines().filter(|line| !line.trim().is_empty());
    let margin = filled.map(|line| line.len() - line.trim_start().len()).min().unwrap_or(0);
    let lines: Vec<&str> = text.lines().map(|line| line.get(margin..).unwrap_or_default()).collect();
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_become_asserts() {
        let module = test_module("adds\n    add(1, 2) == 3\n    add(0, 0) != 1\n    is_even(add(1, 1))\n");
        let parts = [
            "mod tests {\n    use super::*;",
            "    #[test]\n    fn adds() {",
            "        assert_eq!(add(1, 2), 3);",
            "        assert_ne!(add(0, 0), 1);",
            "        assert!(is_even(add(1, 1)));",
        ];
        for part in parts {
            assert!(module.contains(part), "missing {part:?} in\n{module}");
        }
    }

    #[test]
    fn statements_and_items_stay_as_written() {
        let checks = "use std::fmt;\nfn two() -> i32 {\n    2\n}\n\nloops\n    let mut n = 0;\n    \
            for _ in 0..3 {\n        n += two();\n    }\n\n    n == 6\n";
        let file = test_file(checks);
        for part in ["use std::fmt;", "    2\n}", "        n += two();\n    }\n\n    assert_eq!(n, 6);"] {
            assert!(file.contains(part), "missing {part:?} in\n{file}");
        }
    }

    #[test]
    fn a_chain_may_take_several_lines() {
        let file = test_file("chains\n    let n = (0..3)\n        .map(|x| x + 1)\n        .sum();\n    n == 6\n");
        assert!(
            file.contains("    let n = (0..3)\n        .map(|x| x + 1)\n        .sum();\n    assert_eq!(n, 6);"),
            "{file}"
        );
    }

    #[test]
    fn lines_inside_a_text_keep_their_place() {
        let checks = "const LOG: &str = \"\nfirst\n  second\n\";\n\nreads\n    LOG.lines().count() == 3\n";
        let module = test_module(checks);
        assert!(module.contains("    const LOG: &str = \"\nfirst\n  second\n\";\n\n    #[test]"), "{module}");
    }

    #[test]
    fn boss_hp_is_printed_before_it_is_checked() {
        let file = test_file("the_fight\n    let mut hero = hero();\n    HP: duel(&mut hero)\n    hero.is_alive()\n");
        let steps = [
            "let left = duel(&mut hero);",
            "println!(\"HP {left}\");",
            "assert!(left == 0,",
            "assert!(hero.is_alive());",
        ];
        let places: Vec<Option<usize>> = steps.iter().map(|step| file.find(step)).collect();
        assert!(places.iter().all(Option::is_some) && places.is_sorted(), "{places:?} in\n{file}");
    }

    #[test]
    fn marks_go_above_their_test() {
        let file = test_file("#[should_panic]\nfalls\n    fall();\n\n#[tokio::test]\nwaits\n    later().await == 1\n");
        assert!(file.contains("#[test]\n#[should_panic]\nfn falls()"));
        assert!(file.contains("\n\n#[tokio::test]\nasync fn waits()"));
    }

    #[test]
    fn only_the_outer_comparison_is_split() {
        assert_eq!(statement("find(|x| x == 2) == Some(2)", 8), "assert_eq!(find(|x| x == 2), Some(2));");
        assert_eq!(statement("all(|x| x == 2)", 8), "assert!(all(|x| x == 2));");
        assert_eq!(statement("hero == Hero { hp: 1 }", 8), "assert_eq!(hero, Hero { hp: 1 });");
    }

    #[test]
    fn patterns_show_the_value_when_they_fail() {
        let guarded = "(bag.pop(), Some(n) if n == 3)";
        assert_eq!(statement(&format!("matches!{guarded}"), 8), format!("std::assert_matches!{guarded};"));
        assert_eq!(statement("matches!(a, None) || b", 8), "assert!(matches!(a, None) || b);");
    }

    #[test]
    fn long_asserts_are_broken_up() {
        let long = format!("name(\"{}\") == 1", "x".repeat(110));
        assert_eq!(statement(&long, 8).lines().count(), 4);
    }
}
