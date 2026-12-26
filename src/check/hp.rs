use super::report::{Report, Verdict};
use crate::world::{Fight, FightKind};

#[derive(Debug, Clone, PartialEq)]
pub struct Hp {
    pub left: u32,
    pub total: u32,
    pub unit: String,
}

pub struct Foe {
    pub tests: u32,
    pub lines: u32,
    pub banned: u32,
    pub strongest: u32,
}

pub fn hp(fight: &Fight, report: &Report, foe: &Foe) -> Hp {
    let (left, total) = if report.passed() { (0, full(fight, foe)) } else { standing(fight, report, foe) };
    Hp { left: left.min(total), total, unit: fight.unit.clone() }
}

pub fn problems(report: &Report, strongest: u32) -> Hp {
    let left = report.distance().1.max(1);
    let (total, unit) = match &report.verdict {
        Verdict::WontBuild { .. } => (strongest, "error"),
        Verdict::TestsFailed { .. } => (report.tests.map_or(1, |tests| tests.passed + tests.failed), "test"),
        Verdict::WrongOutput { expected, got } => (expected.lines().count().max(got.lines().count()) as u32, "line"),
        Verdict::Forbidden => (left, "word"),
        Verdict::Crashed { .. } => (1, "panic"),
        Verdict::TooSlow { .. } => (1, "endless loop"),
        Verdict::NoTool { .. } => (1, "problem"),
        Verdict::Passed { .. } => return Hp { left: 0, total: 1, unit: "error".into() },
    };
    Hp { left, total: total.max(left), unit: unit.into() }
}

fn full(fight: &Fight, foe: &Foe) -> u32 {
    match fight.kind {
        FightKind::Phases(count) | FightKind::Score(count) => count,
        FightKind::Tests if foe.banned > 0 => foe.banned,
        FightKind::Tests => foe.tests,
        FightKind::Errors => foe.strongest,
        FightKind::Lines => foe.lines,
    }
    .max(1)
}

fn standing(fight: &Fight, report: &Report, foe: &Foe) -> (u32, u32) {
    let whole = full(fight, foe);
    match fight.kind {
        FightKind::Phases(count) if report.built() => (count + 1 - report.phase, whole),
        FightKind::Tests if foe.banned > 0 => {
            let rest = if report.built() { report.failed_tests() } else { 1 };
            at_least((report.banned_words() + rest).max(1), whole)
        }
        FightKind::Tests if report.built() => at_least(report.failed_tests().max(1), whole),
        FightKind::Errors => at_least((report.error_count() + report.failed_tests()).max(1), whole),
        FightKind::Lines if matches!(report.verdict, Verdict::WrongOutput { .. }) => {
            (report.distance().1.max(1), whole)
        }
        FightKind::Score(_) if report.built() => (score(report).unwrap_or(whole), whole),
        FightKind::Phases(_) | FightKind::Tests | FightKind::Lines | FightKind::Score(_) => (whole, whole),
    }
}

fn at_least(left: u32, whole: u32) -> (u32, u32) {
    (left, whole.max(left))
}

fn score(report: &Report) -> Option<u32> {
    match report.failures.iter().find(|failure| failure.is_the_fight()) {
        Some(fight) => fight.hp,
        None => (!report.failures.is_empty()).then_some(1),
    }
}

#[cfg(test)]
mod tests {
    use super::super::report::Tests;
    use super::*;

    const FOE: Foe = Foe { tests: 5, lines: 4, banned: 0, strongest: 1 };

    fn fight(text: &str) -> Fight {
        text.parse().unwrap()
    }

    fn failing(output: &str, passed: u32, failed: u32) -> Report {
        let mut report = Report::from(Verdict::TestsFailed { output: output.into() });
        report.tests = Some(Tests { passed, failed });
        report
    }

    fn broken(errors: usize) -> Report {
        Report::from(Verdict::WontBuild { output: "error: x\n".repeat(errors) })
    }

    fn left(fight: &Fight, report: &Report, foe: &Foe) -> (u32, u32) {
        let hp = hp(fight, report, foe);
        (hp.left, hp.total)
    }

    #[test]
    fn heads_are_failing_tests() {
        assert_eq!(left(&fight("tests heads"), &failing("", 3, 2), &FOE), (2, 5));
        assert_eq!(left(&fight("tests heads"), &broken(9), &FOE), (5, 5));
    }

    #[test]
    fn banned_words_are_hp_too() {
        let foe = Foe { banned: 9, ..FOE };
        let mut report = Report::from(Verdict::Forbidden);
        report.banned = vec![(".clone()".into(), 4)];
        assert_eq!(left(&fight("tests stones"), &report, &foe), (4, 9));
        let mut halfway = broken(3);
        halfway.banned = vec![(".clone()".into(), 2)];
        assert_eq!(left(&fight("tests stones"), &halfway, &foe), (3, 9));
    }

    #[test]
    fn a_missing_word_is_one_step_before_the_win() {
        let mut report = Report::from(Verdict::Forbidden);
        report.missing = vec!["match".into()];
        let wrong = Report::from(Verdict::WrongOutput { expected: "a\nb".into(), got: "x".into() });
        assert!(report.distance() < wrong.distance() && !report.passed());
    }

    #[test]
    fn compile_errors_can_be_hp() {
        let foe = Foe { strongest: 7, ..FOE };
        assert_eq!(left(&fight("errors heads"), &broken(3), &foe), (3, 7));
        assert_eq!(left(&fight("errors heads"), &broken(8), &foe), (8, 8));
    }

    #[test]
    fn wrong_lines_can_be_hp() {
        let books = Verdict::WrongOutput { expected: "a\nb\nc\nd".into(), got: "a\nx\nc".into() };
        assert_eq!(left(&fight("lines lies"), &books.into(), &FOE), (2, 4));
        assert_eq!(left(&fight("lines lies"), &broken(1), &FOE), (4, 4));
    }

    #[test]
    fn phases_fall_one_by_one() {
        let mut report = failing("", 1, 1);
        report.phase = 2;
        assert_eq!(left(&fight("phases 3 rounds"), &report, &FOE), (2, 3));
    }

    #[test]
    fn a_fight_can_report_its_own_hp() {
        let log =
            |test: &str, text: &str| failing(&format!("---- tests::{test} stdout ----\n{text}\nfailures:\n"), 0, 1);
        let duel = fight("score 60 health");
        assert_eq!(left(&duel, &log("the_fight", "HP 50\nHP 34"), &FOE), (34, 60));
        assert_eq!(left(&duel, &log("the_fight", "not yet implemented"), &FOE), (60, 60));
        assert_eq!(left(&duel, &log("healing", "left: 1"), &FOE), (1, 60));
        assert_eq!(left(&duel, &broken(1), &FOE), (60, 60));
    }

    #[test]
    fn every_result_says_what_is_left() {
        let mirror = Verdict::WrongOutput { expected: "a\nb\nc".into(), got: "a\nx".into() };
        let found = [broken(2), failing("", 3, 1), mirror.into(), Verdict::TooSlow { seconds: 1 }.into()]
            .map(|report| problems(&report, 5))
            .map(|hp| (hp.left, hp.total, hp.unit));
        assert_eq!(found.map(|(left, total, _)| (left, total)), [(2, 5), (1, 4), (2, 3), (1, 1)]);
        assert_eq!(problems(&Verdict::Passed { output: String::new() }.into(), 5).left, 0);
    }

    #[test]
    fn a_win_leaves_nothing() {
        let report = Report::from(Verdict::Passed { output: String::new() });
        assert_eq!(left(&fight("tests heads"), &report, &FOE), (0, 5));
    }
}
