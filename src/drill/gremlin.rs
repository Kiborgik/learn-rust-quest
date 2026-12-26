use super::makers::{Whose, code_of};
use super::{Code, Kind, Question};
use crate::check::{self, Verdict};
use crate::dice;
use crate::files;
use crate::lex::{self, Kind as Token};
use crate::parallel::apart;
use crate::player::{DRILL_XP, Save};
use crate::world::{Block, Quest, Trick, World};
use std::sync::mpsc::{self, Receiver};

const MOST_TRIALS: usize = 5;
const ROOM: usize = 7;

pub struct Gremlin {
    news: Receiver<Question>,
}

impl Gremlin {
    pub fn start(world: &'static World, save: &Save, seed: u64) -> Option<Gremlin> {
        let known: Vec<&'static Quest> = world.quests().filter(|quest| save.done.contains(&quest.id)).collect();
        let order = dice::shuffled(seed, known.len());
        let (quest, code) = order.into_iter().find_map(|place| {
            let quest = known[place];
            Some((quest, code_of(world, quest, Whose::Own)?))
        })?;
        let (sender, news) = mpsc::channel();
        apart(move || {
            if let Some(question) = play_a_trick(world, quest, &code, seed) {
                let _ = sender.send(question);
            }
        });
        Some(Gremlin { news })
    }

    pub fn question(&self) -> Option<Question> {
        self.news.try_recv().ok()
    }
}

fn places<'w>(world: &'w World, own: &str) -> Vec<(usize, &'w Trick)> {
    let mut words = String::new();
    for (kind, token) in lex::tokens(own) {
        let is_text = matches!(kind, Token::Text | Token::Comment);
        words += &if is_text { "~".repeat(token.len()) } else { token.to_string() };
    }
    let found = |trick: &'w Trick| -> Vec<(usize, &'w Trick)> {
        let text = if trick.from.contains('"') { own } else { &words };
        text.match_indices(&trick.from).map(|(at, _)| (at, trick)).collect()
    };
    world.tricks.iter().flat_map(found).collect()
}

fn play_a_trick(world: &World, quest: &'static Quest, code: &str, seed: u64) -> Option<Question> {
    let places = places(world, files::own_code(code));
    let order = dice::shuffled(seed, places.len());
    order.into_iter().take(MOST_TRIALS).find_map(|place| {
        let (at, trick) = places[place];
        let changed = format!("{}{}{}", &code[..at], trick.to, &code[at + trick.from.len()..]);
        let report = check::trial(quest, &changed);
        let line = code[..at].matches('\n').count() + 1;
        let old = code.lines().nth(line - 1)?;
        Some(Question {
            title: "WHERE IS THE GREMLIN?".into(),
            who: "gremlin".into(),
            quest,
            ask: vec![Block::Text(format!(
                "This code worked. Then a gremlin changed one sign. {} Which line did it touch?",
                harm(&report.verdict)?
            ))],
            kind: Kind::Line { code: Code::around(&changed, shifted(line, seed), ROOM), right: line },
            explain: vec![
                Block::Text(format!("{} The line was:", trick.about)),
                Block::Code { tag: "rust".into(), body: old.trim().to_string() },
            ],
            xp: DRILL_XP,
            comes_back: false,
        })
    })
}

fn shifted(line: usize, seed: u64) -> usize {
    (line + seed as usize % ROOM).saturating_sub(ROOM / 2).max(1)
}

fn harm(verdict: &Verdict) -> Option<&'static str> {
    match verdict {
        Verdict::WontBuild { .. } => Some("Now it doesn't compile."),
        Verdict::TestsFailed { .. } => Some("Now its tests fail."),
        Verdict::WrongOutput { .. } => Some("Now it prints something else."),
        Verdict::Crashed { .. } => Some("Now it crashes."),
        Verdict::TooSlow { .. } => Some("Now it never stops."),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world;

    #[test]
    fn a_gremlin_only_takes_changes_that_break_the_program() {
        files::empty_home();
        let world = world::small();
        files::sync(world).unwrap();
        let quest = world.quests().next().unwrap();
        let code = code_of(world, quest, Whose::Ours).unwrap()
            + "\nfn half(n: i32) -> bool {\n    let mut sum = n + 1;\n    sum += 1;\n    sum > 3\n}\n";
        for seed in 0..3 {
            let question = play_a_trick(world, quest, &code, dice::hash(&[seed])).unwrap();
            let Kind::Line { code: shown, right } = &question.kind else { panic!("a gremlin asks for a line") };
            let new = shown.text.lines().nth(right - shown.first).unwrap();
            assert_ne!(Some(new), code.lines().nth(right - 1));
            assert!(!check::trial(quest, &code.replacen(code.lines().nth(right - 1).unwrap(), new, 1)).passed());
        }
    }

    #[test]
    fn signs_inside_of_texts_are_safe() {
        let world = world::open().unwrap();
        let code = "fn main() {\n    println!(\"a + b == c\");\n    let c = a + b;\n}\n";
        let lines: Vec<usize> =
            places(world, code).iter().map(|(at, _)| code[..*at].matches('\n').count() + 1).collect();
        assert_eq!(lines, [3]);
    }
}
