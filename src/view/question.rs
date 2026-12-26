use crate::drill::{Answer, Code, Kind, Proof, Question, in_order, letter};
use crate::ui::*;

pub fn question(question: &Question, answer: Option<&Answer>) {
    let reward = if question.xp > 0 { format!("+{} XP", question.xp) } else { String::new() };
    heading_with(&bold(gold(&question.title)), &soft(&reward));
    print_blocks(&question.ask, 2);
    out!();
    match &question.kind {
        Kind::Choice { options, right } => {
            for (place, option) in options.iter().enumerate() {
                let is_given = answer.is_some_and(|answer| answer.given == [place]);
                let (mark, mark_style, style): (_, Style, Style) = match answer {
                    None => (format!("{}) ", letter(place)), |s| bold(s), as_is),
                    Some(_) if place == *right => ("✔  ".to_string(), |s| good(s), as_is),
                    Some(_) if is_given => ("✘  ".to_string(), |s| bad(s), as_is),
                    Some(_) => ("   ".to_string(), as_is, |s| soft(s)),
                };
                say_after(2, &mark, mark_style, option, style);
            }
        }
        Kind::Order { lines, right, proof } => mixed_lines(lines, right, proof, answer),
        Kind::Line { code, right } => numbered(code, answer.map(|_| *right)),
        Kind::Repair { code, .. } => numbered(code, Some(code.marked)),
        Kind::Word { .. } => {}
        Kind::Say => answer.iter().for_each(|answer| say(2, &format!("You: \"{}\"", answer.text), good)),
    }
    let Some(answer) = answer else {
        if !matches!(question.kind, Kind::Choice { .. }) {
            out!();
            say(2, &question.how(), soft);
        }
        return;
    };
    out!();
    match answer.is_right {
        true => out!("  {} {}", bold(good(praise(&question.kind, answer))), gold(&reward)),
        false if question.comes_back => out!("  {} You will see this question again.", bold(bad("✘ No."))),
        false => say_after(2, "✘ No. ", |s| bold(bad(s)), &answer.note, as_is),
    }
    print_blocks(&question.explain, 2);
}

fn praise(kind: &Kind, answer: &Answer) -> &'static str {
    let is_known = match kind {
        Kind::Say => return "✔ Now I understand!",
        Kind::Repair { .. } => return "✔ It works!",
        Kind::Word { right, .. } => answer.text == *right,
        Kind::Order { lines, right, .. } => in_order(lines, &answer.given) == in_order(lines, right),
        Kind::Choice { .. } | Kind::Line { .. } => true,
    };
    if is_known { "✔ Right!" } else { "✔ I tried it. Yours works, too!" }
}

fn mixed_lines(lines: &[String], right: &[usize], proof: &Proof, answer: Option<&Answer>) {
    let frame = |line: Option<&str>| code_line(&format!("{}  ", soft("│")), "│  ", line.unwrap_or_default().trim());
    let is_filled = |line: &&str| !line.trim().is_empty();
    frame(proof.before.lines().rfind(is_filled));
    let shown: Vec<usize> = if answer.is_some() { right.to_vec() } else { (0..lines.len()).collect() };
    for (place, line) in shown.iter().enumerate() {
        let is_placed = answer.map(|answer| lines[answer.given[place]].trim() == lines[*line].trim());
        let mark = match is_placed {
            None => bold(format!("{})", letter(place))),
            Some(true) => good("✔ "),
            Some(false) => bad("✘ "),
        };
        let text = if answer.is_some() { lines[*line].as_str() } else { lines[*line].trim() };
        code_line(&format!("{mark}   "), "     ", text);
    }
    frame(proof.after.lines().find(is_filled));
}

fn code_line(lead: &str, rest: &str, line: &str) {
    for (place, row) in code_rows(line, cols() - 2 - visible(rest)).iter().enumerate() {
        out!("  {}{row}", if place == 0 { lead.to_string() } else { soft(rest) });
    }
}

fn numbered(code: &Code, marked: Option<usize>) {
    for (line, number) in code.text.lines().zip(code.first..) {
        let is_marked = marked == Some(number);
        let sign = if is_marked { bold(bad(format!("▶{number:>3}"))) } else { soft(format!("{number:>4}")) };
        code_line(&format!("{sign} {} ", soft("│")), "     │ ", line);
    }
}
