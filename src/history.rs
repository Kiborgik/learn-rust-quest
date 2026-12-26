use crate::check::Report;
use crate::diff::{self, Side};
use crate::files;
use crate::lex;
use crate::world::{Quest, World};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};
use std::{fs, io};

const SHOT: &str = "== ";
const FILE: &str = "-- ";
const FOLDER: &str = "history";
const FIXES: &str = "fixes.txt";
const MOST_SHOTS: usize = 80;
const MOST_LINES: usize = 3;
const WON: Step = (0, 0);
const EMPTY: usize = 2;

pub type Step = (u32, u32);

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shot {
    pub time: u64,
    pub distance: Step,
    pub line: usize,
    pub codes: Vec<String>,
    pub files: Vec<(String, String)>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Fix {
    pub code: String,
    pub quest: String,
    pub old: Vec<String>,
    pub new: Vec<String>,
}

pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |time| time.as_secs())
}

impl Shot {
    pub fn take(world: &World, quest: &Quest, report: &Report) -> Shot {
        let mut codes: Vec<String> = report.codes().into_iter().map(String::from).collect();
        codes.extend(report.monster(world).map(String::from).filter(|code| !codes.contains(code)));
        let place = report.errors().first().and_then(|note| note.place());
        Shot {
            time: now(),
            distance: report.distance(),
            line: place.map_or(0, |place| place.line),
            codes,
            files: files::snapshot(quest),
        }
    }

    pub fn is_win(&self) -> bool {
        self.distance == WON
    }

    fn text(&self) -> String {
        let (stage, left) = self.distance;
        let mut text = format!("{SHOT}{} {stage} {left} {} {}\n", self.time, self.line, self.codes.join(","));
        for (path, content) in &self.files {
            text += &format!("{FILE}{} {path}\n{content}\n", content.len());
        }
        text
    }
}

fn parse(text: &str) -> Vec<Shot> {
    let mut shots: Vec<Shot> = Vec::new();
    let mut rest = text;
    while let Some((line, after)) = rest.split_once('\n') {
        rest = after;
        if let Some(facts) = line.strip_prefix(SHOT) {
            shots.extend(shot(facts));
        } else if let Some((length, path)) = line.strip_prefix(FILE).and_then(|file| file.split_once(' '))
            && let Some((content, after)) = length.parse().ok().and_then(|length| rest.split_at_checked(length))
            && let Some(shot) = shots.last_mut()
        {
            shot.files.push((path.to_string(), content.to_string()));
            rest = after.strip_prefix('\n').unwrap_or(after);
        }
    }
    shots
}

fn shot(facts: &str) -> Option<Shot> {
    let mut words = facts.split(' ');
    let mut number = || words.next()?.parse::<u64>().ok();
    let (time, stage, left, line) = (number()?, number()? as u32, number()? as u32, number()? as usize);
    let codes = words.next().unwrap_or_default().split(',').filter(|code| !code.is_empty()).map(String::from).collect();
    Some(Shot { time, distance: (stage, left), line, codes, files: vec![] })
}

fn place_of(quest: &Quest) -> PathBuf {
    files::save_folder().join(FOLDER).join(format!("{}.txt", quest.id))
}

pub fn shots(quest: &Quest) -> Vec<Shot> {
    parse(&fs::read_to_string(place_of(quest)).unwrap_or_default())
}

pub struct Race {
    pub rival: String,
    pub theirs: Vec<Step>,
    pub own: Vec<Step>,
    pub is_record: bool,
}

impl Race {
    pub fn is_over(&self) -> bool {
        self.own.last() == Some(&WON)
    }
}

fn runs(shots: &[Shot]) -> Vec<Vec<Step>> {
    let steps = |run: &[Shot]| run.iter().skip(1).map(|shot| shot.distance).collect();
    shots.split_inclusive(Shot::is_win).map(steps).collect()
}

pub fn race(quest: &Quest, rival: Option<(String, Vec<Step>)>) -> Option<Race> {
    let mut runs = runs(&shots(quest));
    let own = runs.pop()?;
    let best = runs.iter().map(Vec::len).min();
    let first = runs.into_iter().next().filter(|run| !run.is_empty()).map(|run| (String::new(), run));
    let (rival, theirs) = rival.or(first)?;
    let is_record = best.is_none_or(|best| own.len() < best);
    let race = Race { rival, theirs, own, is_record };
    Some(Race { is_record: is_record && race.is_over(), ..race })
}

pub fn best_run(quest: &Quest) -> Option<Vec<Step>> {
    let won = runs(&shots(quest)).into_iter().filter(|run| run.last() == Some(&WON));
    won.min_by_key(Vec::len)
}

pub fn is_from_scratch(quest: &Quest) -> bool {
    let shots = shots(quest);
    let before = shots.len() - usize::from(shots.last().is_some_and(Shot::is_win));
    let start = shots[..before].iter().rposition(Shot::is_win).map_or(0, |won| won + 1);
    let own = |shot: &Shot| {
        shot.files.iter().find(|(path, _)| *path == quest.open).map(|(_, text)| lex::size(files::own_code(text)))
    };
    shots.get(start).and_then(own).is_some_and(|size| size <= EMPTY)
}

pub fn winner(quest: &Quest) -> Option<String> {
    let won = shots(quest).into_iter().rfind(Shot::is_win)?;
    won.files.into_iter().find(|(path, _)| *path == quest.open).map(|(_, text)| text)
}

pub fn add(quest: &Quest, shot: Shot) -> io::Result<()> {
    let mut all = shots(quest);
    if all.last().is_some_and(|last| last.files == shot.files) {
        return Ok(());
    }
    all.push(shot);
    if all.len() > MOST_SHOTS {
        all.remove(1);
    }
    let place = place_of(quest);
    fs::create_dir_all(files::save_folder().join(FOLDER))?;
    fs::write(place, all.iter().map(Shot::text).collect::<String>())
}

pub fn fix(code: &str, quest: &str, before: &Shot, after: &Shot) -> Option<Fix> {
    let mut found: Vec<(usize, Fix)> = Vec::new();
    for (path, old) in &before.files {
        let Some((_, new)) = after.files.iter().find(|(other, _)| other == path) else { continue };
        let sides = diff::lines(old, new);
        let mut line = 0;
        for change in sides.chunk_by(|a, b| (a.0 == Side::Both) == (b.0 == Side::Both)) {
            let start = line + 1;
            line += change.iter().filter(|(side, _)| *side != Side::New).count();
            if change[0].0 == Side::Both {
                continue;
            }
            let of = |wanted: Side| -> Vec<String> {
                let lines = change.iter().filter(|(side, text)| *side == wanted && !text.trim().is_empty());
                lines.map(|(_, text)| text.trim_end().to_string()).take(MOST_LINES).collect()
            };
            let distance = before.line.abs_diff(start);
            let fix = Fix { code: code.into(), quest: quest.into(), old: of(Side::Old), new: of(Side::New) };
            found.push((distance, fix));
        }
    }
    let found = found.into_iter().filter(|(_, fix)| !(fix.old.is_empty() && fix.new.is_empty()));
    found.min_by_key(|(distance, _)| *distance).map(|(_, fix)| fix)
}

pub fn fixes() -> Vec<Fix> {
    let mut fixes: Vec<Fix> = Vec::new();
    for line in fs::read_to_string(files::save_folder().join(FIXES)).unwrap_or_default().lines() {
        if let Some((code, quest)) = line.strip_prefix(SHOT).and_then(|facts| facts.split_once(' ')) {
            fixes.push(Fix { code: code.into(), quest: quest.into(), ..Fix::default() });
        } else if let (Some(fix), Some((sign, text))) = (fixes.last_mut(), line.split_at_checked(1)) {
            if sign == "+" { &mut fix.new } else { &mut fix.old }.push(text.to_string());
        }
    }
    fixes
}

pub fn known(code: &str, quest: &str) -> Option<Fix> {
    fixes().into_iter().find(|fix| fix.code == code && fix.quest != quest)
}

pub fn keep_fix(fix: Fix) -> io::Result<()> {
    let mut all = fixes();
    all.retain(|other| other.code != fix.code);
    all.push(fix);
    let lines = |sign: &str, lines: &[String]| lines.iter().map(|line| format!("{sign}{line}\n")).collect::<String>();
    let text =
        |fix: &Fix| format!("{SHOT}{} {}\n{}{}", fix.code, fix.quest, lines("-", &fix.old), lines("+", &fix.new));
    fs::create_dir_all(files::save_folder())?;
    fs::write(files::save_folder().join(FIXES), all.iter().map(text).collect::<String>())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shot(code: &str, line: usize, text: &str) -> Shot {
        let codes = if code.is_empty() { vec![] } else { vec![code.to_string()] };
        Shot { time: 7, distance: (3, codes.len() as u32), line, codes, files: vec![("a/b.rs".into(), text.into())] }
    }

    #[test]
    fn every_shot_survives_the_round_trip() {
        let odd = "fn a() {}\n== 1 2 3 4 E1\n-- 5 x\nno line end";
        let all = [shot("E0382", 4, odd), shot("", 0, ""), shot("tests", 0, "é\n\n")];
        assert_eq!(parse(&all.iter().map(Shot::text).collect::<String>()), all);
        assert!(parse("nonsense\n== x\n").is_empty());
    }

    #[test]
    fn a_fix_is_the_change_next_to_the_error() {
        let before = shot("E0382", 5, "fn main() {\n    one();\n\n    two();\n    greet(hero);\n}\n");
        let after = shot("", 0, "fn main() {\n    1;\n\n    two();\n    greet(&hero);\n}\n");
        let fix = fix("E0382", "l3_01_move", &before, &after).unwrap();
        assert_eq!((fix.old, fix.new), (vec!["    greet(hero);".to_string()], vec!["    greet(&hero);".to_string()]));
        assert!(super::fix("E0382", "x", &before, &before).is_none());
    }

    #[test]
    fn a_race_runs_against_your_first_run() {
        files::empty_home();
        let quest = crate::world::small().quests().next().unwrap();
        let take = |distance: Step, text: &str| Shot { distance, ..shot("", 0, text) };
        for (place, distance) in [(3, 4), (3, 1), (1, 2), WON].into_iter().enumerate() {
            add(quest, take(distance, &format!("first {place}"))).unwrap();
        }
        assert!(race(quest, None).is_none());
        add(quest, take((3, 4), "again")).unwrap();
        assert_eq!(race(quest, None).unwrap().own, []);
        add(quest, take(WON, "won")).unwrap();
        let race = race(quest, None).unwrap();
        assert_eq!((race.theirs, race.own, race.is_record), (vec![(3, 1), (1, 2), WON], vec![WON], true));
    }

    #[test]
    fn only_the_newest_fix_of_a_code_is_kept() {
        files::empty_home();
        let fix = |code: &str, new: &str| Fix {
            code: code.into(),
            quest: "l1_a".into(),
            old: vec!["  a".into()],
            new: vec![new.into()],
        };
        for one in [fix("E0382", "b"), fix("E0308", "c"), fix("E0382", "d")] {
            keep_fix(one).unwrap();
        }
        assert_eq!(fixes(), [fix("E0308", "c"), fix("E0382", "d")]);
    }

    #[test]
    fn an_old_fix_does_not_give_its_own_quest_away() {
        files::empty_home();
        let from = |quest: &str| {
            keep_fix(Fix { code: "E0382".into(), quest: quest.into(), ..Fix::default() }).unwrap();
            known("E0382", "l3_01_move")
        };
        assert!(from("l3_03_borrow").is_some() && from("l3_01_move").is_none());
    }
}
