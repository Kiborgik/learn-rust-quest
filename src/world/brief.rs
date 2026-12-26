use super::blocks::{Block, FENCE, blocks};
use super::fight::Fight;
use std::collections::BTreeMap;
use std::str::FromStr;

#[derive(Debug)]
pub struct Brief {
    pub title: String,
    pub story: String,
    pub art: Option<String>,
    pub lesson: Vec<Block>,
    pub task: Vec<Block>,
    pub checks: Option<String>,
    pub victory: Vec<Block>,
    pub hints: Vec<Vec<Block>>,
    pub solution: Vec<Block>,
    pub quiz: Quiz,
    pub code: Option<String>,
    pub settings: Settings,
}

#[derive(Debug)]
pub struct Quiz {
    pub question: Vec<Block>,
    pub options: Vec<String>,
    pub answer: usize,
    pub explain: Vec<Block>,
}

#[derive(Debug, Default)]
pub struct Settings {
    pub open: Option<String>,
    pub uses: Vec<String>,
    pub crates: Vec<String>,
    pub test_crates: Vec<String>,
    pub package: Option<String>,
    pub stage: Option<u32>,
    pub tests: Option<String>,
    pub ban: Vec<String>,
    pub must: Vec<Vec<String>>,
    pub fight: Option<Fight>,
    pub skill: Skill,
    pub golden: Goal,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum Goal {
    #[default]
    Short,
    With(String),
    Without(String),
}

impl FromStr for Goal {
    type Err = String;

    fn from_str(text: &str) -> Result<Goal, String> {
        match text.split_once(' ') {
            Some(("with", word)) => Ok(Goal::With(word.into())),
            Some(("without", word)) => Ok(Goal::Without(word.into())),
            _ => Err(format!("a golden goal starts with `with` or `without`: {text}")),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Skill {
    pub name: String,
    pub sentence: String,
}

const RULER: &str = "---\n";
const SPOILERS: &[&str] = &["\n## Checks", "\n## Hints", "\n## Solution"];
const RUST: &str = "```rust";
const RIGHT: &str = "[x] ";
const WRONG: &str = "[ ] ";

impl Brief {
    pub fn parse(source: &str) -> Result<Brief, String> {
        let source = visible(source);
        let (front, body) = split_front(&source);
        let mut parts = Parts::of(blocks(body))?;
        Ok(Brief {
            title: parts.title,
            story: parts.story.ok_or("no story: add a > quote under the title")?,
            art: parts.art,
            lesson: parts.sections.remove("").unwrap_or_default(),
            task: parts.sections.remove("task").ok_or("no Task section")?,
            checks: parts.sections.remove("checks").map(|blocks| code_in(blocks, "Checks")).transpose()?,
            victory: parts.sections.remove("victory").unwrap_or_default(),
            hints: hints(parts.sections.remove("hints").unwrap_or_default())?,
            solution: parts.sections.remove("solution").ok_or("no Solution section")?,
            quiz: quiz(parts.sections.remove("quiz").ok_or("no Quiz section")?)?,
            code: parts.sections.remove("code").map(|blocks| code_in(blocks, "Code")).transpose()?,
            settings: Settings::parse(front)?,
        })
    }

    pub fn expected_output(&self) -> Option<&str> {
        self.task.iter().find_map(|b| match b {
            Block::Code { tag, body } if tag == "output" => Some(body.as_str()),
            _ => None,
        })
    }
}

#[derive(Default)]
struct Parts {
    title: String,
    story: Option<String>,
    art: Option<String>,
    sections: BTreeMap<String, Vec<Block>>,
}

impl Parts {
    fn of(blocks: Vec<Block>) -> Result<Parts, String> {
        let mut parts = Parts::default();
        let mut section = String::new();
        for block in blocks {
            match block {
                Block::Heading { level: 1, text } => parts.title = text,
                Block::Heading { level: 2, text } => section = text.to_lowercase(),
                Block::Quote(text) if section.is_empty() => parts.story = Some(text),
                Block::Code { tag, body } if tag == "art" => parts.art = Some(body),
                other => parts.sections.entry(section.clone()).or_default().push(other),
            }
        }
        if parts.title.is_empty() {
            return Err("no title: start with a # heading".into());
        }
        Ok(parts)
    }
}

pub fn without_spoilers(source: &str) -> String {
    let source = visible(source);
    let (_, body) = split_front(&source);
    let open = SPOILERS.iter().fold(body, |open, title| open.split(title).next().unwrap_or(open));
    format!("{}\n", open.trim())
}

fn visible(source: &str) -> String {
    let mut in_rust = false;
    let mut shown = String::with_capacity(source.len());
    for line in source.lines() {
        let start = line.trim();
        if start.starts_with(FENCE) {
            in_rust = start.starts_with(RUST);
        }
        if !(in_rust && (start == "#" || start.starts_with("# "))) {
            shown += line;
            shown += "\n";
        }
    }
    shown
}

fn split_front(source: &str) -> (&str, &str) {
    source.strip_prefix(RULER).and_then(|rest| rest.split_once(RULER)).unwrap_or(("", source))
}

fn code_in(blocks: Vec<Block>, section: &str) -> Result<String, String> {
    match blocks.into_iter().next() {
        Some(Block::Code { body, .. }) => Ok(body),
        _ => Err(format!("the {section} section needs a code block")),
    }
}

fn hints(blocks: Vec<Block>) -> Result<Vec<Vec<Block>>, String> {
    let mut out: Vec<Vec<Block>> = Vec::new();
    for block in blocks {
        match block {
            Block::Item { text, .. } => out.push(vec![Block::Text(text)]),
            more => out.last_mut().ok_or("hints must be a list")?.push(more),
        }
    }
    if out.len() < 2 {
        return Err("give at least 2 hints".into());
    }
    Ok(out)
}

fn quiz(blocks: Vec<Block>) -> Result<Quiz, String> {
    let mut quiz = Quiz { question: vec![], options: vec![], answer: 0, explain: vec![] };
    let mut right = Vec::new();
    for block in blocks {
        match block {
            Block::Item { text, .. } if text.starts_with(RIGHT) || text.starts_with(WRONG) => {
                if text.starts_with(RIGHT) {
                    right.push(quiz.options.len());
                }
                quiz.options.push(text[RIGHT.len()..].to_string());
            }
            Block::Code { body, .. } if quiz.options.is_empty() => {
                quiz.question.push(Block::Code { tag: RUST.trim_prefix(FENCE).into(), body });
            }
            other if quiz.options.is_empty() => quiz.question.push(other),
            other => quiz.explain.push(other),
        }
    }
    let [answer] = right[..] else {
        return Err("mark exactly one quiz option with [x]".into());
    };
    quiz.answer = answer;
    if quiz.question.is_empty() || quiz.explain.is_empty() || !(3..=6).contains(&quiz.options.len()) {
        return Err("a quiz needs a question, 3 to 6 options and an explanation".into());
    }
    Ok(quiz)
}

impl Settings {
    fn parse(front: &str) -> Result<Settings, String> {
        let mut settings = Settings::default();
        for line in front.lines().filter(|l| !l.trim().is_empty()) {
            let (key, value) = line.split_once(':').ok_or_else(|| format!("bad setting: {line}"))?;
            let value = value.trim();
            let words = || value.split_whitespace().map(String::from).collect();
            let list = |text: &str, sign: &str| -> Vec<String> { text.split(sign).map(String::from).collect() };
            match key.trim() {
                "open" => settings.open = Some(value.to_string()),
                "uses" => settings.uses = words(),
                "crates" => settings.crates = words(),
                "test crates" => settings.test_crates = words(),
                "package" => settings.package = Some(value.to_string()),
                "stage" => settings.stage = Some(value.parse().map_err(|_| format!("bad stage: {value}"))?),
                "tests" => settings.tests = Some(value.to_string()),
                "ban" => settings.ban = list(value, ", "),
                "must" => settings.must = value.split(", ").map(|choice| list(choice, " or ")).collect(),
                "fight" => settings.fight = Some(value.parse()?),
                "skill" => {
                    let (name, sentence) = value.split_once(" | ").ok_or("a skill is a name | a sentence")?;
                    settings.skill = Skill { name: name.into(), sentence: sentence.into() };
                }
                "golden" => settings.golden = value.parse()?,
                other => return Err(format!("unknown setting: {other}")),
            }
        }
        Ok(settings)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::fight::FightKind;

    const SAMPLE: &str = "---
open: src/forge.rs
crates: serde toml
ban: .clone(), for * in
must: step_by, if let or matches!
fight: phases 3 rounds
---
# Sharp Edge

> A dull day at the forge.

Read me.

## Task

Print it:

```output
hello
```

## Hints

- Look.
- Look again.

## Solution

```diff
-hallo
+hello
```

## Quiz

Why?

- [ ] no
- [x] yes
- [ ] maybe

Because.
";

    #[test]
    fn reads_every_part() {
        let brief = Brief::parse(SAMPLE).unwrap();
        assert_eq!(brief.title, "Sharp Edge");
        assert_eq!(brief.lesson.len(), 1);
        assert_eq!((brief.hints.len(), brief.solution.len()), (2, 1));
        assert_eq!((brief.quiz.options.len(), brief.quiz.answer), (3, 1));
        assert_eq!(brief.expected_output(), Some("hello"));
    }

    #[test]
    fn reads_settings() {
        let settings = Brief::parse(SAMPLE).unwrap().settings;
        assert_eq!(settings.open.as_deref(), Some("src/forge.rs"));
        assert_eq!(settings.crates, ["serde", "toml"]);
        assert_eq!(settings.ban, [".clone()", "for * in"]);
        assert_eq!(settings.must, [vec!["step_by"], vec!["if let", "matches!"]]);
        assert_eq!(settings.fight.unwrap().kind, FightKind::Phases(3));
    }

    #[test]
    fn players_get_no_spoilers() {
        let open = without_spoilers(SAMPLE);
        assert!(open.starts_with("# Sharp Edge") && open.contains("## Task"));
        assert!(["## Hints", "## Solution", "[x]", "fight:"].iter().all(|spoiler| !open.contains(spoiler)));
    }

    #[test]
    fn hidden_lines_stay_hidden() {
        let source = "# Title\n```rust\n# fn main() {\nlet a = 1;\n#\n#[derive(Debug)]\n```\n# x\n";
        assert_eq!(visible(source), "# Title\n```rust\nlet a = 1;\n#[derive(Debug)]\n```\n# x\n");
    }

    #[test]
    fn refuses_broken_briefs() {
        for (from, to) in [
            ("# Sharp", "Sharp"),
            ("> A dull", "A dull"),
            ("## Task", "## Tusk"),
            ("## Solution", "## Sulution"),
            ("- [x] yes", "- [ ] yes"),
            ("- Look again.\n", ""),
            ("open:", "opne:"),
            ("Because.", ""),
        ] {
            assert!(Brief::parse(&SAMPLE.replace(from, to)).is_err(), "accepted a brief without {from}");
        }
    }
}
