use super::lines::{self, several};
use crate::check::{Failure, Note, Place, Report, Verdict};
use crate::history::Fix;
use crate::player::Save;
use crate::ui::*;
use crate::world::{Beast, World};
use std::cmp::Ordering;

const LISTED: usize = 4;
const FULL_FAILURES: usize = 2;
const MOST_LINES: usize = 60;
const SHOULD_BE: &str = "should be:";

pub fn verdict(world: &World, report: &Report, turn: u32) {
    let shout = |style: Style, text: &str| out!("{} {}\n", style("✘".into()), bold(style(text.into())));
    let words = |kind: &str| world.say(kind, turn as usize);
    match &report.verdict {
        Verdict::Passed { .. } => out!("\n  {}", bold(good("✔ It passes."))),
        Verdict::WontBuild { output } => {
            shout(bad, words("Wont build"));
            compiler_errors(&report.errors(), output);
        }
        Verdict::WrongOutput { expected, got } => {
            shout(gold, words("Wrong output"));
            difference(expected, got);
        }
        Verdict::TestsFailed { output } => {
            shout(gold, words("Tests failed"));
            failing_tests(&report.failures, output);
        }
        Verdict::Crashed { output } => {
            shout(bad, words("Crashed"));
            raw(output);
        }
        Verdict::TooSlow { seconds } => {
            shout(gold, words("Too slow"));
            say(0, &format!("I waited {seconds} seconds."), as_is);
            out!();
        }
        Verdict::NoTool { problem } => {
            shout(bad, "The Rust tools did not start.");
            say(2, problem, as_is);
        }
        Verdict::Forbidden if report.banned.is_empty() => out!("\n  {}\n", bold(good(lines::RIGHT_RESULT))),
        Verdict::Forbidden => shout(gold, words("Forbidden")),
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
    say(2, &text, soft);
}

fn compiler_errors(errors: &[&Note], output: &str) {
    let Some((first, others)) = errors.split_first() else { return raw(output) };
    code_note(&show(&first.text), cols()).iter().for_each(|line| out!("{line}"));
    out!();
    if others.is_empty() {
        return;
    }
    let mut groups: Vec<(String, Vec<String>)> = Vec::new();
    for note in others {
        let place = note.place().map(|place| place.line.to_string());
        match groups.iter_mut().find(|(title, _)| *title == note.title()) {
            Some((_, places)) => places.extend(place),
            None => groups.push((note.title(), place.into_iter().collect())),
        }
    }
    for (title, places) in groups.iter().take(LISTED) {
        let place = match &places[..] {
            [] => String::new(),
            [line] => format!("line {line}: "),
            lines => format!("lines {}: ", lines.join(", ")),
        };
        say_after(0, "✘ ", bad, &format!("{place}{title}"), as_is);
    }
    if groups.len() > LISTED {
        out!("  {}", soft(format!("...and {} more", groups.len() - LISTED)));
    }
    say(0, "Start with the first error. Then some of the others often go away.", soft);
    out!();
}

pub fn advice(warnings: &[&Note]) {
    if let Some(first) = warnings.first() {
        say(2, "It works. But the compiler has a tip for you:", gold);
        code_note(&show(&first.text), cols()).iter().for_each(|line| out!("{line}"));
        out!();
    }
}

fn failing_tests(failures: &[Failure], output: &str) {
    if failures.is_empty() {
        return raw(output);
    }
    for failure in failures.iter().take(FULL_FAILURES) {
        let place = Place::read(&failure.place).map_or(String::new(), |place| format!("line {}", place.line));
        out!("{} {}  {}", bad("✘"), bold(short_name(&failure.test)), soft(place));
        let lines = failure.message.lines().take(MOST_LINES).flat_map(|line| fold(line, cols() - 2));
        lines.for_each(|line| out!("  {line}"));
        out!();
    }
    for failure in failures.iter().skip(FULL_FAILURES) {
        out!("{} {}", bad("✘"), short_name(&failure.test));
    }
}

fn short_name(test: &str) -> &str {
    test.trim_prefix("tests::")
}

fn difference(expected: &str, got: &str) {
    let (wanted, given): (Vec<&str>, Vec<&str>) = (expected.lines().collect(), got.lines().collect());
    let room = cols().saturating_sub(SHOULD_BE.len() + 5);
    let (wanted_rows, given_rows) = (rows_of(&wanted, room), rows_of(&given, room));
    let nothing = [soft("(nothing here)")];
    let show = |lead: &str, rows: &[String], style: Style| {
        for (place, row) in rows.iter().enumerate() {
            let lead = if place == 0 { lead.to_string() } else { " ".repeat(visible(lead)) };
            out!("  {lead} {}", style(row.clone()));
        }
    };
    for i in 0..wanted.len().max(given.len()) {
        let rows = given_rows.get(i).map_or(&nothing[..], Vec::as_slice);
        match wanted_rows.get(i) {
            Some(_) if wanted.get(i) == given.get(i) => show(&good("✔"), rows, as_is),
            Some(should) => {
                show(&bad("✘"), rows, as_is);
                show(&format!("  {}", soft(SHOULD_BE)), should, bold);
            }
            None => show(&format!("{} {}", bad("✘"), soft("extra:")), rows, as_is),
        }
    }
    out!();
}

fn raw(output: &str) {
    let text = show(output.trim_end());
    let lines = text.lines().take(MOST_LINES).flat_map(|line| fold(line, cols()));
    lines.for_each(|line| out!("{line}"));
    out!();
}

pub fn progress(before: &Report, now: &Report) {
    let ((old_stage, old), (stage, count)) = (before.distance(), now.distance());
    let line = match (stage.cmp(&old_stage), count.cmp(&old)) {
        (Ordering::Less, _) if !before.built() && now.built() => good("⬆ It builds now!"),
        (Ordering::Equal, Ordering::Less) => good(format!("⬆ Better: {old} → {count} left.")),
        (Ordering::Equal, Ordering::Greater) if !now.built() => {
            soft(format!("{old} → {count} errors. That is normal: after a fix, the compiler often finds more."))
        }
        (Ordering::Equal, Ordering::Greater) => gold(format!("⬇ More than before: {old} → {count}.")),
        _ => return,
    };
    out!("{}\n", bold(line));
}

pub fn known(world: &World, save: &Save, fix: &Fix) {
    let quest = world.quest(&fix.quest).map_or(String::new(), |quest| format!(" in {}", quest.code));
    let friend = &world.monster(&fix.code).face.tame();
    let who =
        if save.is_tame(&fix.code) { format!("{} It is tame.", friend.mini()) } else { "You know this one.".into() };
    out!();
    let what = if fix.new.is_empty() { "took this out" } else { "changed this" };
    say(0, &format!("**{who}** Last time{quest} you {what}:"), good);
    fix.old.iter().for_each(|line| out!("{}", bad(cut(&format!("- {}", line.trim_start()), cols()))));
    fix.new.iter().for_each(|line| out!("{}", good(cut(&format!("+ {}", line.trim_start()), cols()))));
}

pub fn monster(save: &Save, beast: &Beast, report: &Report) {
    let place = report.errors().first().and_then(|note| note.place());
    let place = place.map_or(String::new(), |place| format!(" hides in line {}", place.line));
    let new = if save.beasts.get(&beast.code).is_none_or(|&met| met <= 1) { " New in your book." } else { "" };
    say(0, &format!("**{}**{place}.{new}", beast.name), foe);
    if !report.errors().is_empty() {
        say(0, &beast.meaning, as_is);
    }
    say(0, &format!("**Weakness:** {}", beast.remedy), as_is);
}
