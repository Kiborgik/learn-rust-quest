use super::lines::{self, several};
use crate::check::{Failure, Hp, Note, Report, Verdict};
use crate::player::Save;
use crate::ui::*;
use crate::world::World;
use std::cmp::Ordering;

const BAR: usize = 20;
const FULL_ERRORS: usize = 2;
const FULL_FAILURES: usize = 2;
const BEASTS: usize = 2;
const MOST_LINES: usize = 60;

pub fn verdict(report: &Report, turn: u32) {
    let shout = |style: Style, lines: &[&str]| {
        println!("\n  {} {}\n", style("✘".into()), bold(style(lines[turn as usize % lines.len()].into())));
    };
    match &report.verdict {
        Verdict::Passed { .. } => println!("\n  {}", bold(green("✔ It passes."))),
        Verdict::WontBuild { output } => {
            shout(red, lines::WONT_BUILD);
            compiler_errors(&report.errors(), output);
        }
        Verdict::WrongOutput { expected, got } => {
            shout(yellow, lines::WRONG_OUTPUT);
            difference(expected, got);
        }
        Verdict::TestsFailed { output } => {
            shout(yellow, lines::TESTS_FAILED);
            failing_tests(&report.failures, output);
        }
        Verdict::Crashed { output } => {
            shout(red, lines::CRASHED);
            raw(output);
        }
        Verdict::TooSlow { seconds } => {
            shout(yellow, &["It never stops!"]);
            say(
                2,
                &format!(
                    "I waited {seconds} seconds. Look for a loop that can't end, or a lock that is never released."
                ),
                as_is,
            );
        }
        Verdict::NoTool { problem } => {
            shout(red, &["The Rust tools did not start."]);
            say(2, problem, as_is);
        }
        Verdict::Forbidden if report.banned.is_empty() => println!("\n  {}\n", bold(green(lines::RIGHT_RESULT))),
        Verdict::Forbidden => shout(yellow, lines::FORBIDDEN),
    }
    if report.built() && !report.banned.is_empty() {
        let words = report.banned.iter().map(|(word, count)| format!("`{word}` ×{count}"));
        say(2, &format!("Not allowed here: {}", words.collect::<Vec<_>>().join(", ")), as_is);
    }
    if !report.missing.is_empty() {
        let words: Vec<String> = report.missing.iter().map(|word| format!("`{word}`")).collect();
        say(2, &format!("One more step: use {} here.", words.join(" and ")), as_is);
    }
}

pub fn status(report: &Report) {
    let text = match &report.verdict {
        Verdict::Passed { .. } => {
            "You have won this quest already. Type **restore** to play it again, or press Enter to go on.".into()
        }
        Verdict::WontBuild { .. } => {
            format!("Right now: {}. Press Enter to see more.", several(report.error_count(), "compiler error"))
        }
        Verdict::TestsFailed { .. } if report.tests.is_some() => {
            format!(
                "Right now: it builds. Still failing: {}. Press Enter to see more.",
                several(report.failed_tests(), "test")
            )
        }
        _ => "Right now: it builds, but it isn't right yet. Press Enter to see why.".into(),
    };
    say(2, &text, dim);
}

fn compiler_errors(errors: &[&Note], output: &str) {
    if errors.is_empty() {
        return raw(output);
    }
    for note in errors.iter().take(FULL_ERRORS) {
        println!("{}\n", show(&note.text));
    }
    if errors.len() > FULL_ERRORS {
        let more = errors.len() - FULL_ERRORS;
        say(2, &format!("...and {more} more. Start with the first error. Then some of the others often go away."), dim);
    }
}

pub fn advice(warnings: &[&Note]) {
    if let Some(first) = warnings.first() {
        println!();
        say(2, "It works. But the compiler has a tip for you:", yellow);
        println!("{}", show(&first.text));
    }
}

fn failing_tests(failures: &[Failure], output: &str) {
    if failures.is_empty() {
        return raw(output);
    }
    for failure in failures.iter().take(FULL_FAILURES) {
        println!("  {} {}  {}", red("✘"), bold(short_name(&failure.test)), dim(&failure.place));
        for line in failure.message.lines().take(MOST_LINES) {
            println!("      {line}");
        }
        println!();
    }
    for failure in failures.iter().skip(FULL_FAILURES) {
        println!("  {} {}", red("✘"), short_name(&failure.test));
    }
}

fn short_name(test: &str) -> &str {
    test.trim_prefix("tests::")
}

fn difference(expected: &str, got: &str) {
    let (wanted, given): (Vec<&str>, Vec<&str>) = (expected.lines().collect(), got.lines().collect());
    for i in 0..wanted.len().max(given.len()) {
        match (wanted.get(i), given.get(i)) {
            (Some(a), Some(b)) if a == b => println!("  {} {b}", green("✔")),
            (Some(a), b) => {
                println!("  {} {}", red("✘"), b.map_or(dim("(nothing here)"), |b| b.to_string()));
                println!("    {} {}", dim("should be:"), bold(a));
            }
            (None, b) => println!("  {} {}  {}", red("✘"), b.unwrap_or(&""), dim("this line is extra")),
        }
    }
}

fn raw(output: &str) {
    let text = show(output.trim_end());
    for line in text.lines().take(MOST_LINES) {
        println!("  {line}");
    }
}

pub fn progress(before: &Report, now: &Report) {
    let ((old_stage, old), (stage, count)) = (before.distance(), now.distance());
    let line = match (stage.cmp(&old_stage), count.cmp(&old)) {
        (Ordering::Less, _) if !before.built() && now.built() => green("⬆ It builds now!"),
        (Ordering::Equal, Ordering::Less) => green(format!("⬆ Better: {old} → {count} left.")),
        (Ordering::Equal, Ordering::Greater) if !now.built() => {
            dim(format!("{old} → {count} errors. That is normal: after a fix, the compiler often finds more."))
        }
        (Ordering::Equal, Ordering::Greater) => yellow(format!("⬇ More than before: {old} → {count}.")),
        _ => return,
    };
    println!("\n  {}", bold(line));
}

pub fn beasts(world: &World, save: &Save, codes: &[&str]) {
    let known = codes.iter().filter_map(|code| world.beast(code));
    for beast in known.take(BEASTS) {
        let new = save.beasts.get(&beast.code).is_none_or(|&met| met <= 1);
        let tag = if new { ", new in your bestiary" } else { "" };
        let text = format!("**{}** ({}{tag}). {} {}", beast.name, beast.code, beast.meaning, beast.remedy);
        say_after(2, "🐾 ", as_is, &text, as_is);
    }
}

pub fn boss_hp(hp: &Hp) {
    let left = dim(format!("{}/{} {} left", hp.left, hp.total, hp.unit));
    println!("\n  {} {} {left}", bold(red("👹 Boss HP")), bar_with(hp.left, hp.total, BAR, red));
}

pub fn test_meter(report: &Report) {
    if let Some(tests) = report.tests {
        let total = tests.passed + tests.failed;
        let count = dim(format!("{}/{total} pass", tests.passed));
        println!("\n  {} {} {count}", bold("Tests"), bar(tests.passed, total, BAR));
    }
}
