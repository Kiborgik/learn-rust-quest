mod gremlin;
mod makers;

pub use gremlin::Gremlin;
pub use makers::{Whose, any, nemesis, teach};

use crate::dice;
use crate::world::{Block, Quest};

const LETTERS: &str = "abcdefgh";
const SENTENCE: usize = 3;
pub const WINS: (u32, u32) = (0, 1);

#[derive(Clone)]
pub enum Kind {
    Choice { options: Vec<String>, right: usize },
    Order { lines: Vec<String>, right: Vec<usize>, proof: Proof },
    Word { right: String, proof: Proof },
    Line { code: Code, right: usize },
    Repair { code: Code, proof: Proof },
    Say,
}

#[derive(Clone)]
pub struct Proof {
    pub quest: &'static Quest,
    pub before: String,
    pub after: String,
    pub bound: (u32, u32),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Code {
    pub text: String,
    pub first: usize,
    pub marked: usize,
}

impl Code {
    pub fn around(code: &str, line: usize, room: usize) -> Code {
        let own = crate::files::own_code(code);
        let start = line.saturating_sub(room).max(1);
        let before = own.lines().skip(start - 1).take(line - start);
        let first = start + before.take_while(|line| matches!(line.trim(), "" | "}")).count();
        let text: Vec<&str> = own.lines().skip(first - 1).take(line + room + 1 - first).collect();
        Code { text: text.join("\n"), first, marked: line }
    }
}

#[derive(Clone)]
pub struct Question {
    pub title: String,
    pub who: String,
    pub quest: &'static Quest,
    pub ask: Vec<Block>,
    pub kind: Kind,
    pub explain: Vec<Block>,
    pub xp: u32,
    pub comes_back: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Answer {
    pub is_right: bool,
    pub given: Vec<usize>,
    pub text: String,
    pub note: String,
}

pub fn in_order<'a>(lines: &'a [String], order: &[usize]) -> Vec<&'a str> {
    order.iter().map(|line| lines[*line].trim()).collect()
}

pub fn letter(place: usize) -> char {
    LETTERS.chars().nth(place).unwrap_or('?')
}

impl Question {
    pub fn quiz(quest: &'static Quest, title: &str, xp: u32) -> Question {
        let quiz = &quest.brief.quiz;
        let order = dice::shuffled(dice::hash(quest.id.as_bytes()), quiz.options.len());
        Question {
            title: title.to_string(),
            who: "echo".into(),
            quest,
            ask: quiz.question.clone(),
            kind: Kind::Choice {
                options: order.iter().map(|&option| quiz.options[option].clone()).collect(),
                right: order.iter().position(|&option| option == quiz.answer).unwrap_or(0),
            },
            explain: quiz.explain.clone(),
            xp,
            comes_back: true,
        }
    }

    pub fn judge(&self, typed: &str) -> Option<Answer> {
        let text = typed.trim().to_string();
        let letters = |most: usize| -> Option<Vec<usize>> {
            let place = |sign: char| LETTERS.find(sign.to_ascii_lowercase()).filter(|given| *given < most);
            text.chars().filter(|sign| !sign.is_whitespace()).map(place).collect()
        };
        let (is_right, given) = match &self.kind {
            Kind::Choice { options, right } => {
                let given = letters(options.len())?;
                let [one] = given[..] else { return None };
                (one == *right, given)
            }
            Kind::Order { lines, right, .. } => {
                let given = letters(lines.len())?;
                let mut all = given.clone();
                all.sort_unstable();
                if !all.into_iter().eq(0..lines.len()) {
                    return None;
                }
                (in_order(lines, &given) == in_order(lines, right), given)
            }
            Kind::Line { code, right } => {
                let line = text
                    .parse()
                    .ok()
                    .filter(|line| (code.first..code.first + code.text.lines().count()).contains(line))?;
                (line == *right, vec![line])
            }
            Kind::Word { right, .. } if !text.is_empty() => (text == *right, vec![]),
            Kind::Repair { .. } if !text.is_empty() => (false, vec![]),
            Kind::Say if text.split_whitespace().count() >= SENTENCE => (true, vec![]),
            Kind::Word { .. } | Kind::Repair { .. } | Kind::Say => return None,
        };
        Some(Answer { is_right, given, text, note: String::new() })
    }

    pub fn proof(&self, answer: &Answer) -> Option<(&Proof, String)> {
        let (proof, middle) = match &self.kind {
            Kind::Order { lines, proof, .. } => {
                (proof, answer.given.iter().map(|line| lines[*line].as_str()).collect::<Vec<_>>().join("\n"))
            }
            Kind::Word { proof, .. } | Kind::Repair { proof, .. } => (proof, answer.text.clone()),
            Kind::Choice { .. } | Kind::Line { .. } | Kind::Say => return None,
        };
        (!answer.is_right).then(|| (proof, format!("{}{middle}{}", proof.before, proof.after)))
    }

    pub fn how(&self) -> String {
        match &self.kind {
            Kind::Choice { options, .. } => format!("Type a letter from a to {}.", letter(options.len() - 1)),
            Kind::Order { lines, .. } => format!(
                "Type all letters in the right order, like {}.",
                LETTERS[..lines.len()].chars().rev().collect::<String>()
            ),
            Kind::Word { .. } => "Type the missing word.".into(),
            Kind::Line { .. } => "Type the number of the line.".into(),
            Kind::Repair { .. } => "Type the whole line again, so that it works.".into(),
            Kind::Say => "Explain it in one sentence.".into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_choice_needs_one_known_letter() {
        let quest = crate::world::open().unwrap().quest("l1_01_hello").unwrap();
        let question = Question::quiz(quest, "QUIZ", 5);
        let Kind::Choice { options, right } = &question.kind else { panic!("a quiz has options") };
        assert_eq!(options.iter().filter(|option| quest.brief.quiz.options.contains(option)).count(), options.len());
        assert_eq!(options[*right], quest.brief.quiz.options[quest.brief.quiz.answer]);
        let typed = letter(*right).to_uppercase().to_string();
        let answer = question.judge(&format!(" {typed} ")).unwrap();
        assert_eq!((answer.is_right, answer.given), (true, vec![*right]));
        assert!(["", "z", "ab"].iter().all(|typed| question.judge(typed).is_none()));
    }
}
