use crate::ansi;
use std::path::Path;

#[derive(Debug, Clone, PartialEq)]
pub struct Note {
    pub error: bool,
    pub code: Option<String>,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Failure {
    pub test: String,
    pub place: String,
    pub message: String,
    pub hp: Option<u32>,
}

const SUMMARIES: &[&str] = &[
    "aborting due to",
    "could not compile",
    "For more information about",
    "Some errors have detailed explanations",
    " emitted",
    "build failed",
];
const BACKTRACE_TIP: &str = "note: run with `RUST_BACKTRACE";
const PANIC: &str = " panicked at ";
const CHAPTER: &str = "failures:";
const FIGHT: &str = "the_fight";
const HP: &str = "HP ";

impl Failure {
    pub fn is_the_fight(&self) -> bool {
        self.test.rsplit("::").next() == Some(FIGHT)
    }
}

pub fn notes(output: &str) -> Vec<Note> {
    let mut found: Vec<Note> = Vec::new();
    let mut inside = false;
    for line in output.lines() {
        let plain = ansi::strip(line);
        let error = plain.strip_prefix("error");
        if SUMMARIES.iter().any(|s| plain.contains(s)) {
            inside = false;
        } else if let Some(rest) = error.or(plain.strip_prefix("warning")) {
            inside = true;
            let code = rest.strip_prefix('[').and_then(|r| r.split_once(']')).map(|(code, _)| code.to_string());
            found.push(Note { error: error.is_some(), code, text: line.to_string() });
        } else if inside && let Some(note) = found.last_mut() {
            note.text += "\n";
            note.text += line;
        }
    }
    for note in &mut found {
        note.text.truncate(note.text.trim_end().len());
    }
    found
}

pub fn failures(output: &str) -> Vec<Failure> {
    let mut found: Vec<Failure> = Vec::new();
    let mut inside = false;
    for line in ansi::strip(output).lines() {
        if let Some(test) = line.strip_prefix("---- ").and_then(|l| l.strip_suffix(" stdout ----")) {
            inside = true;
            found.push(Failure { test: test.to_string(), ..Failure::default() });
        } else if line == CHAPTER {
            inside = false;
        } else if inside && let Some(failure) = found.last_mut() {
            if failure.is_the_fight()
                && let Some(hp) = line.strip_prefix(HP).and_then(|hp| hp.parse().ok())
            {
                failure.hp = Some(hp);
                continue;
            }
            match line.split_once(PANIC) {
                Some((_, place)) if failure.place.is_empty() => {
                    let place = place.trim_end_matches(':');
                    if !Path::new(place).is_absolute() {
                        failure.place = place.to_string();
                    }
                }
                _ if line.starts_with(BACKTRACE_TIP) => {}
                _ if line.is_empty() && failure.message.ends_with("\n\n") => {}
                _ => {
                    failure.message += line;
                    failure.message += "\n";
                }
            }
        }
    }
    for failure in &mut found {
        failure.message = failure.message.trim_matches('\n').trim_end().to_string();
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_compiler_messages() {
        let output = "\u{1b}[33mwarning\u{1b}[0m: unused variable\n --> a.rs:1\n\n\
            \u{1b}[31merror[E0382]\u{1b}[0m: borrow of moved value\n --> a.rs:4\n  |\n\n\
            error: expected `;`\n --> a.rs:9\n\n\
            error: aborting due to 2 previous errors; 1 warning emitted\n\n\
            For more information about this error, try `rustc --explain E0382`.\n";
        let found = notes(output);
        let facts: Vec<_> = found.iter().map(|n| (n.error, n.code.as_deref(), n.text.lines().count())).collect();
        assert_eq!(facts, [(false, None, 2), (true, Some("E0382"), 3), (true, None, 2)]);
    }

    #[test]
    fn digests_failing_tests() {
        let output = "running 2 tests\ntest tests::a ... FAILED\n\nfailures:\n\n\
            ---- tests::a stdout ----\nmy own print\n\n\
            thread 'tests::a' (77) panicked at exercises/a.rs:40:9:\n\
            assertion `left == right` failed\n  left: 3\n right: 4\n\
            note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n\n\n\
            failures:\n    tests::a\n\ntest result: FAILED. 1 passed; 1 failed; 0 ignored\n";
        let [failure] = &failures(output)[..] else { panic!("one test failed") };
        assert_eq!((failure.test.as_str(), failure.place.as_str()), ("tests::a", "exercises/a.rs:40:9"));
        assert_eq!(failure.message.lines().count(), 5);
        assert!(failure.message.starts_with("my own print") && failure.message.ends_with("right: 4"));
    }
}
