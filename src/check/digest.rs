use crate::ansi;
use crate::world::World;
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

impl Note {
    pub fn title(&self) -> String {
        let first = ansi::strip(self.text.lines().next().unwrap_or_default());
        first.split_once(": ").map_or(first.clone(), |(_, title)| title.to_string())
    }

    pub fn place(&self) -> Option<Place> {
        let text = ansi::strip(&self.text);
        text.lines().find_map(|line| Place::read(line.trim_start().strip_prefix(ARROW)?))
    }

    pub fn code<'a>(&'a self, world: &'a World) -> &'a str {
        self.code.as_deref().unwrap_or_else(|| world.code_for(&self.title()))
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Place {
    pub file: String,
    pub line: usize,
}

impl Place {
    pub fn read(text: &str) -> Option<Place> {
        let mut parts = text.trim().rsplitn(3, ':');
        let line = parts.nth(1)?.parse().ok()?;
        Some(Place { file: parts.next()?.to_string(), line })
    }
}

const ARROW: &str = "--> ";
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

pub fn panics(output: &str) -> String {
    let output = ansi::strip(output);
    let lines: Vec<&str> = output.lines().filter(|line| !line.starts_with(BACKTRACE_TIP)).collect();
    let mut told: Vec<(String, String, usize)> = Vec::new();
    for block in lines.chunk_by(|_, next| !next.contains(PANIC)) {
        let text = block.join("\n").trim_end().to_string();
        let (thread, text) = match text.split_once(PANIC) {
            Some((thread, rest)) => (thread.split(" (").next().unwrap_or(thread).to_string() + PANIC, rest.to_string()),
            None => (String::new(), text),
        };
        match told.iter_mut().find(|(_, other, _)| *other == text) {
            Some((.., times)) => *times += 1,
            None => told.push((thread, text, 0)),
        }
    }
    let again = |times: usize| match times {
        0 => String::new(),
        1 => "\nThe same happened once more.".to_string(),
        _ => format!("\nThe same happened {times} more times."),
    };
    let parts: Vec<String> = told.into_iter().map(|(thread, text, times)| thread + &text + &again(times)).collect();
    parts.join("\n\n").trim_start_matches('\n').to_string()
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
        assert_eq!(found[1].title(), "borrow of moved value");
        assert_eq!(found[2].place(), None);
        assert_eq!(Place::read("C:\\my games\\a.rs:4:13"), Some(Place { file: "C:\\my games\\a.rs".into(), line: 4 }));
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

    #[test]
    fn the_same_panic_is_told_once() {
        let panic = |id: u32, place: &str| format!("\nthread '<unnamed>' ({id}) panicked at {place}:\nnot yet\n");
        let tip = "note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n";
        let output = format!("hi\n{}{tip}{}{}", panic(1, "a.rs:9:5"), panic(2, "a.rs:9:5"), panic(3, "b.rs:1:1"));
        let told = panics(&output);
        assert_eq!(told.matches(PANIC).count(), 2);
        assert!(told.starts_with("hi\n") && !told.contains("(1)") && !told.contains(BACKTRACE_TIP));
        assert_eq!(panics("only a print\n"), "only a print");
    }
}
