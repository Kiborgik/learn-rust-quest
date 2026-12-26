use super::{Code, Kind, Proof, Question, WINS};
use crate::dice;
use crate::files;
use crate::history;
use crate::lex::{self, Kind as Token};
use crate::player::{DRILL_XP, NEMESIS_XP, Save};
use crate::world::{Block, Quest, World};
use std::cmp::Reverse;

const TURNS: u64 = 24;
const OPTIONS: usize = 4;
const INNER_LINES: std::ops::RangeInclusive<usize> = 3..=6;
const AROUND: usize = 4;
const GAP: &str = "____";
const GAPS: &[&str] = &[
    "let", "mut", "match", "for", "in", "if", "else", "while", "loop", "return", "move", "impl", "struct", "enum",
    "break", "continue", "Some", "None", "Ok", "Err", "Self", "where", "dyn", "as",
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Whose {
    Own,
    Ours,
}

type Maker = fn(&'static World, &'static Quest, Whose, u64) -> Option<Question>;
const MAKERS: &[Maker] = &[old_quiz, order, gap, monster];

pub fn any(world: &'static World, save: &Save, whose: Whose, seed: u64) -> Option<Question> {
    let known: Vec<&'static Quest> = world.quests().filter(|quest| save.done.contains(&quest.id)).collect();
    let makers = if whose == Whose::Own { MAKERS } else { &MAKERS[..MAKERS.len() - 1] };
    (0..TURNS).filter(|_| !known.is_empty()).find_map(|turn| {
        let seed = dice::hash(&(seed.wrapping_add(turn)).to_le_bytes());
        let quest = known[(seed >> 16) as usize % known.len()];
        makers[(seed >> 8) as usize % makers.len()](world, quest, whose, seed)
    })
}

fn text(words: String) -> Block {
    Block::Text(words)
}

fn code_block(body: String) -> Block {
    Block::Code { tag: "rust".into(), body }
}

pub fn is_one_file(quest: &Quest) -> bool {
    quest.package.is_none() && quest.brief.settings.uses.is_empty()
}

pub fn code_of(world: &World, quest: &Quest, whose: Whose) -> Option<String> {
    let ours = || Some(files::solution(world, quest).ok()?.into_iter().find(|file| file.path == quest.open)?.solved);
    let own = (whose == Whose::Own).then(|| history::winner(quest)).flatten();
    Some(quest).filter(|quest| is_one_file(quest)).and(own.or_else(ours))
}

fn old_quiz(_: &'static World, quest: &'static Quest, _: Whose, _: u64) -> Option<Question> {
    Some(Question { comes_back: false, ..Question::quiz(quest, "DO YOU STILL KNOW IT?", DRILL_XP) })
}

fn order(world: &'static World, quest: &'static Quest, whose: Whose, seed: u64) -> Option<Question> {
    let code = code_of(world, quest, whose)?;
    let inner = |item: &lex::Item| item.text.lines().count().saturating_sub(2);
    let items: Vec<lex::Item> = lex::items(files::own_code(&code))
        .into_iter()
        .filter(|item| item.name.starts_with("fn ") && INNER_LINES.contains(&inner(item)) && item.text.ends_with("\n}"))
        .collect();
    let item = items.get(seed as usize % items.len().max(1))?;
    let start = code.find(item.text)? + item.text.find('\n')? + 1;
    let body = &item.text[item.text.find('\n')? + 1..item.text.rfind('\n')?];
    let right: Vec<&str> = body.lines().collect();
    let is_shuffled =
        |order: &Vec<usize>| order.iter().map(|line| right[*line].trim()).ne(right.iter().map(|line| line.trim()));
    let order = (0..TURNS).map(|turn| dice::shuffled(seed.wrapping_add(turn * 7919), right.len())).find(is_shuffled)?;
    let proof =
        Proof { quest, before: code[..start].to_string(), after: code[start + body.len()..].to_string(), bound: WINS };
    Some(Question {
        title: "PUT IT IN ORDER".into(),
        who: "shuffler".into(),
        quest,
        ask: vec![text("Somebody mixed up the lines of this function.".into())],
        kind: Kind::Order {
            lines: order.iter().map(|line| right[*line].to_string()).collect(),
            right: (0..right.len()).map(|line| order.iter().position(|other| *other == line).unwrap_or(0)).collect(),
            proof,
        },
        explain: vec![],
        xp: DRILL_XP,
        comes_back: false,
    })
}

fn gap(world: &'static World, quest: &'static Quest, whose: Whose, seed: u64) -> Option<Question> {
    let code = code_of(world, quest, whose)?;
    let own = files::own_code(&code);
    let (mut at, mut last) = (0, "");
    let mut places = Vec::new();
    for (kind, token) in lex::tokens(own) {
        let is_method = kind == Token::Name && last == ".";
        if is_method || GAPS.contains(&token) || kind == Token::Macro {
            places.push((at, token));
        }
        at += token.len();
        last = token;
    }
    let (at, word) = *places.get(seed as usize % places.len().max(1))?;
    let (before, after) = (&own[..at], &own[at + word.len()..]);
    let line = before.matches('\n').count() + 1;
    let shown = Code::around(&format!("{before}{GAP}{after}"), line, AROUND);
    Some(Question {
        title: "WHAT IS MISSING?".into(),
        who: "thief".into(),
        quest,
        ask: vec![text("One word fell out of this code.".into()), code_block(shown.text.trim_end().to_string())],
        kind: Kind::Word {
            right: word.to_string(),
            proof: Proof { quest, before: before.to_string(), after: code[at + word.len()..].to_string(), bound: WINS },
        },
        explain: vec![text(format!("The word is `{word}`."))],
        xp: DRILL_XP,
        comes_back: false,
    })
}

fn monster(world: &'static World, quest: &'static Quest, _: Whose, seed: u64) -> Option<Question> {
    let shots = history::shots(quest);
    let shot = shots.iter().find(|shot| shot.line > 0 && !shot.codes.is_empty())?;
    let beast = world.beast(&shot.codes[0])?;
    let (_, code) = shot.files.iter().find(|(path, _)| *path == quest.open)?;
    let others = dice::shuffled(seed, world.beasts.len()).into_iter().map(|place| &world.beasts[place]);
    let others = others.filter(|other| other.code.starts_with('E') && other.code != beast.code).take(OPTIONS - 1);
    let mut options: Vec<String> = others.map(|other| other.meaning.clone()).collect();
    let right = seed as usize % OPTIONS;
    options.insert(right.min(options.len()), beast.meaning.clone());
    Some(Question {
        title: "WHO LIVES HERE?".into(),
        who: "shadow".into(),
        quest,
        ask: vec![
            text(format!("This is an old try of yours. The compiler stopped in line {}. What did it say?", shot.line)),
            code_block(Code::around(code, shot.line, AROUND).text),
        ],
        kind: Kind::Choice { options, right },
        explain: vec![text(format!("It was **{}** ({}). {}", beast.name, beast.code, beast.remedy))],
        xp: DRILL_XP,
        comes_back: false,
    })
}

pub fn teach(quest: &'static Quest) -> Question {
    let skill = &quest.brief.settings.skill;
    Question {
        title: format!("EXPLAIN: {}", skill.name.to_uppercase()),
        who: "apprentice".into(),
        quest,
        ask: vec![text(format!("I am new here. Please explain **{}** to me. When do I need this?", skill.name))],
        kind: Kind::Say,
        explain: vec![text(format!("The book says: {}", skill.sentence))],
        xp: DRILL_XP,
        comes_back: false,
    }
}

pub fn nemesis(world: &'static World, save: &Save) -> Option<(String, Question)> {
    let mut codes: Vec<&String> = save.beasts.keys().filter(|code| !save.is_tame(code)).collect();
    codes.sort_by_key(|code| Reverse((save.beasts[*code] as usize).saturating_sub(3 * save.times_beaten(code))));
    let quests: Vec<&'static Quest> = world.quests().filter(|quest| is_one_file(quest)).collect();
    let past: Vec<_> =
        quests.iter().flat_map(|quest| history::shots(quest).into_iter().map(move |shot| (*quest, shot))).collect();
    codes.into_iter().find_map(|code| {
        let is_it = |shot: &history::Shot| shot.line > 0 && shot.codes.first() == Some(code);
        let (quest, shot) = past.iter().rfind(|(_, shot)| is_it(shot))?;
        let (_, text) = shot.files.iter().find(|(path, _)| *path == quest.open)?;
        Some((code.clone(), repair(world, quest, code, text, shot)?))
    })
}

fn repair(world: &World, quest: &'static Quest, code: &str, old: &str, shot: &history::Shot) -> Option<Question> {
    let beast = world.beast(code)?;
    let start: usize = old.split_inclusive('\n').take(shot.line - 1).map(str::len).sum();
    let line = old[start..].lines().next()?;
    let known = history::fixes().into_iter().find(|fix| fix.code == code).filter(|fix| !fix.new.is_empty());
    let change = known.map(|fix| {
        let lines =
            |sign: &str, lines: &[String]| lines.iter().map(|line| format!("{sign}{line}\n")).collect::<String>();
        Block::Code { tag: "diff".into(), body: lines("-", &fix.old) + &lines("+", &fix.new) }
    });
    let mut explain = vec![text(format!("{} Weakness: {}", beast.meaning, beast.remedy))];
    explain.extend(change);
    Some(Question {
        title: "REPAIR IT".into(),
        who: code.to_string(),
        quest,
        ask: vec![text(format!(
            "{} You wrote this once, and **{}** stopped you in line {}.",
            beast.code, beast.name, shot.line
        ))],
        kind: Kind::Repair {
            code: Code::around(old, shot.line, AROUND),
            proof: Proof {
                quest,
                before: old[..start].to_string(),
                after: old[start + line.len()..].to_string(),
                bound: shot.distance,
            },
        },
        explain,
        xp: NEMESIS_XP,
        comes_back: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check;
    use crate::drill::Answer;
    use crate::world;

    fn solved(ids: &[&str]) -> Save {
        Save { done: ids.iter().map(|id| id.to_string()).collect(), ..Save::default() }
    }

    fn works(question: &Question, answer: &Answer) -> bool {
        question.proof(answer).is_none_or(|(proof, code)| check::trial(proof.quest, &code).distance() < proof.bound)
    }

    #[test]
    fn every_solved_quest_makes_a_good_question() {
        let world = world::open().unwrap();
        let mut kinds = [0; 3];
        for quest in world.quests().filter(|quest| is_one_file(quest)) {
            for seed in 0..4 {
                if let Some(Question { kind: Kind::Order { lines, right, proof }, .. }) =
                    order(world, quest, Whose::Ours, seed)
                {
                    let code: Vec<&str> = right.iter().map(|line| lines[*line].as_str()).collect();
                    let whole = format!("{}{}{}", proof.before, code.join("\n"), proof.after);
                    assert_eq!(Some(whole), code_of(world, quest, Whose::Ours), "{}", quest.id);
                    assert!(
                        crate::drill::in_order(&lines, &(0..lines.len()).collect::<Vec<_>>())
                            != crate::drill::in_order(&lines, &right)
                    );
                    kinds[0] += 1;
                }
                if let Some(Question { kind: Kind::Word { right, proof }, .. }) = gap(world, quest, Whose::Ours, seed) {
                    assert_eq!(
                        Some(format!("{}{right}{}", proof.before, proof.after)),
                        code_of(world, quest, Whose::Ours)
                    );
                    kinds[1] += 1;
                }
                kinds[2] += usize::from(any(world, &solved(&[&quest.id]), Whose::Ours, seed).is_some());
            }
        }
        assert!(kinds.iter().all(|count| *count > 100), "{kinds:?}");
        assert!(any(world, &solved(&[]), Whose::Ours, 1).is_none());
    }

    #[test]
    fn another_right_answer_counts_after_a_trial() {
        files::empty_home();
        let quest = world::small().quests().next().unwrap();
        let output = quest.brief.expected_output().unwrap();
        let proof = Proof {
            quest,
            before: "fn main() {\n    let text = ".into(),
            after: format!("{output:?};\n    print!(\"{{text}}\");\n}}\n"),
            bound: WINS,
        };
        let question = Question { kind: Kind::Word { right: "x".into(), proof }, ..teach(quest) };
        assert!(works(&question, &question.judge("&").unwrap()));
        assert!(!works(&question, &question.judge("!").unwrap()));
    }

    #[test]
    fn a_nemesis_comes_back_with_your_own_code() {
        files::empty_home();
        let world = world::small();
        let quest = world.quests().next().unwrap();
        let shot = |time, line, codes: &[&str], text: &str| history::Shot {
            time,
            distance: if codes.is_empty() { (0, 0) } else { (3, 1) },
            line,
            codes: codes.iter().map(|code| code.to_string()).collect(),
            files: vec![(quest.open.clone(), text.to_string())],
        };
        let output = quest.brief.expected_output().unwrap();
        let code =
            |word: &str| format!("fn main() {{\n    let n: i32 = {word};\n    print!(\"{{}}\", {output:?});\n}}\n");
        history::add(quest, shot(1, 2, &["E0308"], &code("\"one\""))).unwrap();
        history::add(quest, shot(2, 0, &[], &code("1"))).unwrap();
        let mut save = solved(&[&quest.id]);
        assert!(nemesis(world, &save).is_none());
        save.beasts.insert("E0308".into(), 4);
        let (beast, question) = nemesis(world, &save).unwrap();
        assert_eq!(beast, "E0308");
        assert!(works(&question, &question.judge("    let n: i32 = 7;").unwrap()));
        assert!(!works(&question, &question.judge("    let n: i32 = \"seven\";").unwrap()));
        assert!(monster(world, quest, Whose::Own, 5).is_some());
    }
}
