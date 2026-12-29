use super::moments::Show;
use crate::check::{Report, Verdict};
use crate::lex;
use crate::scene::{Crash, RollOver, Tower};
use crate::ui::*;
use std::collections::BTreeSet;

const PANICKED: &str = " panicked at ";

pub fn disaster(report: &Report, code: &str, stage: Option<Stage>, seen: &mut BTreeSet<&'static str>) -> Option<Show> {
    let output = match &report.verdict {
        Verdict::Crashed { output } | Verdict::TestsFailed { output } => output,
        _ => return None,
    };
    let stage = stage.filter(|stage| stage.up().is_some())?;
    let (room, rows) = (stage.room, stage.rows);
    if output.contains("overflowed its stack") && seen.insert("tower") {
        return covered(Tower { name: own_caller(code), room, rows }, stage, true);
    }
    if output.contains("with overflow") && seen.insert("overflow") {
        let is_below_zero = output.contains("subtract with overflow") || output.contains("negate with overflow");
        return covered(RollOver { is_below_zero, room, rows }, stage, true);
    }
    let Verdict::Crashed { .. } = &report.verdict else { return None };
    let (whole, page) = last_page()?;
    let why = output.lines().skip_while(|line| !line.contains(PANICKED)).nth(1).unwrap_or("your program panicked");
    let words = cut(&format!(" BOOM! {why} "), whole.room);
    let is_new = seen.insert("crash");
    covered(Crash { page, words, is_short: !is_new, room: whole.room }, whole, is_new)
}

fn covered(film: impl Film + 'static, stage: Stage, is_new: bool) -> Option<Show> {
    let time = if is_new { reading(&film.in_words()) } else { GLANCE };
    Some(Show { stage: Some(stage), film: Box::new(Held(Box::new(film), time)), tune: "crash" })
}

fn own_caller(code: &str) -> String {
    let calls_itself = |item: &lex::Item| {
        let name = item.name.strip_prefix("fn ")?.to_string();
        (item.text.matches(&format!("{name}(")).count() > 1).then_some(name)
    };
    lex::items(code).iter().find_map(calls_itself).unwrap_or_else(|| "main".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn a_tower_is_built_from_the_function_that_calls_itself() {
        let code = "fn main() {\n    count(3);\n}\n\nfn count(n: u32) -> u32 {\n    1 + count(n)\n}\n";
        assert_eq!(own_caller(code), "count");
        assert_eq!(own_caller("fn main() {}"), "main");
    }

    #[test]
    fn every_disaster_stays_until_it_is_read() {
        let place = page(&[Shot::BIG], &|shot| stage(&Tower { name: "main".into(), room: 48, rows: 9 }, shot));
        let panic = "thread 'main' panicked at a.rs:1:1:\nindex out of bounds: the len is 3 but the index is 7\n";
        let overflows = ["overflowed its stack", "attempt to subtract with overflow", "attempt to add with overflow"];
        for output in overflows.into_iter().chain([panic]) {
            let report = Verdict::Crashed { output: output.to_string() }.into();
            let show = disaster(&report, "fn main() {}", place, &mut BTreeSet::new()).unwrap();
            let time = stays(&*show.film);
            assert!(time >= Duration::from_millis(1_500), "{output} stays {time:?}");
        }
    }

    #[test]
    fn a_normal_test_failure_is_no_disaster() {
        let output = "thread 'a' panicked at a.rs:1:1:\nassertion failed\n".to_string();
        let mut seen = BTreeSet::new();
        assert!(disaster(&Verdict::TestsFailed { output }.into(), "", None, &mut seen).is_none() && seen.is_empty());
    }
}
