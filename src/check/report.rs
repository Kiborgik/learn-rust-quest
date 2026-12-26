use super::digest::{Failure, Note, failures, notes};
use crate::ansi;
use crate::world::World;

#[derive(Debug, Clone, PartialEq)]
pub enum Verdict {
    Passed { output: String },
    WontBuild { output: String },
    WrongOutput { expected: String, got: String },
    TestsFailed { output: String },
    Crashed { output: String },
    TooSlow { seconds: u64 },
    NoTool { problem: String },
    Forbidden,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tests {
    pub passed: u32,
    pub failed: u32,
}

#[derive(Debug, Clone)]
pub struct Report {
    pub verdict: Verdict,
    pub notes: Vec<Note>,
    pub failures: Vec<Failure>,
    pub tests: Option<Tests>,
    pub banned: Vec<(String, u32)>,
    pub missing: Vec<String>,
    pub phase: u32,
    pub rounds: Vec<bool>,
}

impl From<Verdict> for Report {
    fn from(verdict: Verdict) -> Report {
        let (notes, failures) = match &verdict {
            Verdict::WontBuild { output } => (notes(output), vec![]),
            Verdict::TestsFailed { output } => (vec![], failures(output)),
            _ => (vec![], vec![]),
        };
        Report { verdict, notes, failures, tests: None, banned: vec![], missing: vec![], phase: 1, rounds: vec![] }
    }
}

impl Report {
    pub fn passed(&self) -> bool {
        matches!(self.verdict, Verdict::Passed { .. })
    }

    pub fn built(&self) -> bool {
        !matches!(self.verdict, Verdict::WontBuild { .. } | Verdict::NoTool { .. })
    }

    pub fn errors(&self) -> Vec<&Note> {
        self.notes.iter().filter(|n| n.error).collect()
    }

    pub fn warnings(&self) -> Vec<&Note> {
        self.notes.iter().filter(|n| !n.error).collect()
    }

    pub fn error_count(&self) -> u32 {
        self.errors().len() as u32
    }

    pub fn monster<'a>(&'a self, world: &'a World) -> Option<&'a str> {
        Some(match &self.verdict {
            Verdict::Passed { .. } | Verdict::NoTool { .. } => return None,
            Verdict::WontBuild { .. } => self.errors().first()?.code(world),
            Verdict::TestsFailed { .. } => "tests",
            Verdict::WrongOutput { .. } => "output",
            Verdict::Crashed { .. } => "panic",
            Verdict::TooSlow { .. } => "loop",
            Verdict::Forbidden => "rule",
        })
    }

    pub fn codes(&self) -> Vec<&str> {
        let mut codes: Vec<&str> = Vec::new();
        for code in self.notes.iter().filter(|n| n.error).filter_map(|n| n.code.as_deref()) {
            if !codes.contains(&code) {
                codes.push(code);
            }
        }
        codes
    }

    pub fn failed_tests(&self) -> u32 {
        self.tests.map_or(0, |t| t.failed)
    }

    pub fn banned_words(&self) -> u32 {
        self.banned.iter().map(|(_, count)| count).sum()
    }

    pub fn distance(&self) -> (u32, u32) {
        match &self.verdict {
            Verdict::Passed { .. } => (0, 0),
            Verdict::Forbidden => (1, self.banned_words() + self.missing.len() as u32),
            Verdict::TestsFailed { .. } => (1, self.failed_tests() + self.banned_words()),
            Verdict::WrongOutput { expected, got } => (1, wrong_lines(expected, got)),
            Verdict::Crashed { .. } | Verdict::TooSlow { .. } => (2, 1),
            Verdict::WontBuild { .. } => (3, self.error_count()),
            Verdict::NoTool { .. } => (4, 1),
        }
    }
}

fn wrong_lines(expected: &str, got: &str) -> u32 {
    let longest = expected.lines().count().max(got.lines().count());
    (0..longest).filter(|&i| expected.lines().nth(i) != got.lines().nth(i)).count() as u32
}

pub fn count_tests(output: &str) -> Option<Tests> {
    let mut total = Tests { passed: 0, failed: 0 };
    for line in ansi::strip(output).lines() {
        let Some((_, summary)) = line.split_once("test result:") else { continue };
        total.passed += number_before(summary, " passed");
        total.failed += number_before(summary, " failed");
    }
    (total.passed + total.failed > 0).then_some(total)
}

pub fn rounds(output: &str) -> Vec<bool> {
    let round = |line: &str| match line.strip_prefix("test ")?.rsplit_once(" ... ")?.1 {
        "ok" => Some(true),
        "FAILED" => Some(false),
        _ => None,
    };
    ansi::strip(output).lines().filter_map(round).collect()
}

fn number_before(summary: &str, word: &str) -> u32 {
    summary.split([';', '.']).find_map(|part| part.trim().strip_suffix(word)?.parse().ok()).unwrap_or(0)
}

pub fn same_text(a: &str, b: &str) -> bool {
    tidy(a) == tidy(b)
}

pub fn tidy(text: &str) -> String {
    let lines: Vec<&str> = text.lines().map(str::trim_end).collect();
    lines.join("\n").trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_tests_over_several_binaries() {
        let output = "running 3 tests\n\
            test result: \u{1b}[31mFAILED\u{1b}[0m. 1 passed; 2 failed; 0 ignored\n\
            test result: ok. 4 passed; 0 failed; 0 ignored; finished in 0.01s\n";
        assert_eq!(count_tests(output), Some(Tests { passed: 5, failed: 2 }));
        assert_eq!(count_tests("test result: ok. 0 passed; 0 failed;"), None);
        let order = "test tests::a ... \u{1b}[32mok\u{1b}[m\ntest tests::b ... FAILED\ntest result: FAILED. 1 passed\n";
        assert_eq!(rounds(order), [true, false]);
        assert_eq!(count_tests("error[E0308]: mismatched types"), None);
    }

    #[test]
    fn each_error_code_is_named_once() {
        let output = "error[E0382]: moved\nwarning: unused\nerror[E0382]: moved\nerror: expected x\n";
        let report = Report::from(Verdict::WontBuild { output: output.into() });
        assert_eq!((report.error_count(), report.codes(), report.warnings().len()), (3, vec!["E0382"], 1));
    }

    #[test]
    fn distance_shrinks_on_the_way_to_a_win() {
        let builds = |n: usize| Report::from(Verdict::WontBuild { output: "error: x\n".repeat(n) });
        let output = |got: &str| Report::from(Verdict::WrongOutput { expected: "a\nb".into(), got: got.into() });
        let win = Report::from(Verdict::Passed { output: String::new() });
        let steps = [builds(5), builds(2), output("x"), output("a"), win].map(|r| r.distance());
        assert!(steps.is_sorted_by(|a, b| a > b), "{steps:?}");
    }

    #[test]
    fn output_compares_without_trailing_space() {
        assert!(same_text("a  \r\nb\n\n", "a\nb"));
        assert!(!same_text("a\nb", "a\n b"));
    }
}
