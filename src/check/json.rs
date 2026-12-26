use std::str::Chars;

pub fn text(line: &str, key: &str) -> Option<String> {
    let start = format!("\"{key}\":\"");
    let mut chars = line[line.find(&start)? + start.len()..].chars();
    let mut text = String::new();
    loop {
        match chars.next()? {
            '"' => return Some(text),
            '\\' => text.push(escaped(&mut chars)?),
            c => text.push(c),
        }
    }
}

fn escaped(chars: &mut Chars) -> Option<char> {
    Some(match chars.next()? {
        'n' => '\n',
        't' => '\t',
        'r' => '\r',
        'b' => '\x08',
        'f' => '\x0c',
        'u' => {
            let digits: String = chars.by_ref().take(4).collect();
            char::from_u32(u32::from_str_radix(&digits, 16).ok()?).unwrap_or(char::REPLACEMENT_CHARACTER)
        }
        other => other,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_text_of_a_key() {
        let line = r#"{"rendered":null,"path":"C:\\a\\b.rs","rendered":"\u001b[1mno \"x\"\n\t🦀"}"#;
        assert_eq!(text(line, "path").as_deref(), Some(r"C:\a\b.rs"));
        assert_eq!(text(line, "rendered").as_deref(), Some("\x1b[1mno \"x\"\n\t🦀"));
        assert_eq!((text(line, "name"), text(r#"{"open":"never ends"#, "open")), (None, None));
    }
}
