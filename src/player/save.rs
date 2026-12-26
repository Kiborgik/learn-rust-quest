use super::Echo;
use super::rewards::MOST_TORCHES;
use crate::files;
use crate::world::{Art, Quest, Region, Spot, World};
use std::collections::{BTreeMap, BTreeSet};
use std::mem::take;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};
use std::{fs, io};

type Set = BTreeSet<String>;
type Counts = BTreeMap<String, u32>;
type Texts = BTreeMap<String, String>;

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Save {
    pub at: String,
    pub name: String,
    pub hat: String,
    pub skin: String,
    pub oath: String,
    pub bag: String,
    pub rival: String,
    pub xp: u32,
    pub day: u32,
    pub streak: u32,
    pub best_streak: u32,
    pub bonus_day: u32,
    pub torches: u32,
    pub echoes_right: u32,
    pub sound: u32,
    pub luck: u32,
    pub rested: u32,
    pub dungeon_day: u32,
    pub strength: u32,
    pub patience: u32,
    pub memory: u32,
    pub curiosity: u32,
    pub done: Set,
    pub hinted: Set,
    pub quiz_right: Set,
    pub quiz_done: Set,
    pub awards: Set,
    pub first_try: Set,
    pub beaten: Set,
    pub hats: Set,
    pub facts: Set,
    pub golden: Set,
    pub seals: Set,
    pub plus: Set,
    pub tries: Counts,
    pub beasts: Counts,
    pub days: Counts,
    pub notes: Texts,
    pub taught: Texts,
    pub echoes: BTreeMap<String, Echo>,
}

#[derive(Debug, PartialEq)]
pub enum Day {
    Same,
    Next,
    SavedByTorch,
    Fresh,
}

const SECONDS_PER_DAY: u64 = 86_400;
const TAME: usize = 3;

fn file() -> PathBuf {
    files::save_folder().join("progress.txt")
}

pub fn today() -> u32 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| (d.as_secs() / SECONDS_PER_DAY) as u32)
}

impl Save {
    fn texts(&mut self) -> [(&'static str, &mut String); 7] {
        [
            ("at", &mut self.at),
            ("name", &mut self.name),
            ("hat", &mut self.hat),
            ("skin", &mut self.skin),
            ("oath", &mut self.oath),
            ("bag", &mut self.bag),
            ("rival", &mut self.rival),
        ]
    }

    fn numbers(&mut self) -> [(&'static str, &mut u32); 15] {
        [
            ("xp", &mut self.xp),
            ("day", &mut self.day),
            ("streak", &mut self.streak),
            ("best_streak", &mut self.best_streak),
            ("bonus_day", &mut self.bonus_day),
            ("torches", &mut self.torches),
            ("echoes_right", &mut self.echoes_right),
            ("sound", &mut self.sound),
            ("luck", &mut self.luck),
            ("rested", &mut self.rested),
            ("dungeon_day", &mut self.dungeon_day),
            ("strength", &mut self.strength),
            ("patience", &mut self.patience),
            ("memory", &mut self.memory),
            ("curiosity", &mut self.curiosity),
        ]
    }

    fn sets(&mut self) -> [(&'static str, &mut Set); 12] {
        [
            ("done", &mut self.done),
            ("hint", &mut self.hinted),
            ("quiz", &mut self.quiz_right),
            ("answered", &mut self.quiz_done),
            ("achievement", &mut self.awards),
            ("first_try", &mut self.first_try),
            ("beaten", &mut self.beaten),
            ("owns", &mut self.hats),
            ("fact", &mut self.facts),
            ("golden", &mut self.golden),
            ("seal", &mut self.seals),
            ("plus", &mut self.plus),
        ]
    }

    fn counts(&mut self) -> [(&'static str, &mut Counts); 3] {
        [("tries", &mut self.tries), ("beast", &mut self.beasts), ("wins", &mut self.days)]
    }

    fn sentences(&mut self) -> [(&'static str, &mut Texts); 2] {
        [("note", &mut self.notes), ("taught", &mut self.taught)]
    }

    pub fn times_beaten(&self, code: &str) -> usize {
        self.beaten.iter().filter(|entry| entry.split_once(' ').is_some_and(|(beaten, _)| beaten == code)).count()
    }

    pub fn is_tame(&self, code: &str) -> bool {
        self.times_beaten(code) >= TAME
    }

    pub fn friend(&self) -> Option<&str> {
        let codes = self.beaten.iter().filter_map(|entry| Some(entry.split_once(' ')?.0));
        codes.filter(|code| self.is_tame(code)).max_by_key(|code| self.times_beaten(code))
    }

    pub fn has_hat(&self, art: &Art, hat: &str) -> bool {
        self.hats.contains(hat) || art.form_hats(self.xp).any(|own| own == hat)
    }

    pub fn exists() -> bool {
        file().is_file()
    }

    pub fn load() -> Save {
        let mut save = Save::parse(&fs::read_to_string(file()).unwrap_or_default());
        save.forget_lost_streak(today());
        save
    }

    pub fn parse(text: &str) -> Save {
        let mut save = Save::default();
        for (key, value) in text.lines().filter_map(|line| line.split_once('=')) {
            save.set(key.trim(), value.trim());
        }
        save
    }

    fn set(&mut self, key: &str, value: &str) {
        if let Some((_, text)) = self.texts().into_iter().find(|(k, _)| *k == key) {
            *text = value.to_string();
        } else if let Some((_, number)) = self.numbers().into_iter().find(|(k, _)| *k == key) {
            *number = value.parse().unwrap_or(0);
        } else if let Some((_, set)) = self.sets().into_iter().find(|(k, _)| *k == key) {
            set.insert(value.to_string());
        } else if let Some((_, counts)) = self.counts().into_iter().find(|(k, _)| *k == key) {
            if let Some((name, count)) = value.split_once(' ') {
                counts.insert(name.to_string(), count.parse().unwrap_or(1));
            }
        } else if let Some((_, texts)) = self.sentences().into_iter().find(|(k, _)| *k == key) {
            texts.extend(value.split_once(' ').map(|(id, text)| (id.to_string(), text.to_string())));
        } else if key == "echo"
            && let [id, level, due] = value.split(' ').collect::<Vec<_>>()[..]
            && let (Ok(level), Ok(due)) = (level.parse(), due.parse())
        {
            self.echoes.insert(id.to_string(), Echo { level, due });
        }
    }

    pub fn text(&self) -> String {
        let mut save = self.clone();
        let mut lines: Vec<String> = Vec::new();
        lines.extend(
            save.texts().into_iter().filter(|(_, text)| !text.is_empty()).map(|(key, text)| format!("{key}={text}")),
        );
        lines.extend(save.numbers().map(|(key, number)| format!("{key}={number}")));
        for (key, set) in save.sets() {
            lines.extend(set.iter().map(|value| format!("{key}={value}")));
        }
        for (key, counts) in save.counts() {
            lines.extend(counts.iter().map(|(name, count)| format!("{key}={name} {count}")));
        }
        for (key, texts) in save.sentences() {
            lines.extend(texts.iter().map(|(id, text)| format!("{key}={id} {text}")));
        }
        lines.extend(self.echoes.iter().map(|(id, e)| format!("echo={id} {} {}", e.level, e.due)));
        lines.join("\n") + "\n"
    }

    pub fn store(&self) -> io::Result<()> {
        let target = file();
        let draft = target.with_extension("tmp");
        fs::create_dir_all(files::save_folder())?;
        fs::write(&draft, self.text())?;
        fs::rename(&draft, &target)
    }

    pub fn heal(&mut self, world: &World) -> bool {
        let before = self.clone();
        let id = |id: &str| world.moved(id).map_or(id.to_string(), |quest| quest.id.clone());
        let place = |entry: String| match entry.rsplit_once(' ') {
            Some((what, last)) => format!("{what} {}", id(last)),
            None => id(&entry),
        };
        self.at = place(take(&mut self.at));
        for (_, set) in self.sets() {
            *set = take(set).into_iter().map(place).collect();
        }
        for (_, counts) in self.counts() {
            *counts = take(counts).into_iter().map(|(id, count)| (place(id), count)).collect();
        }
        for (_, texts) in self.sentences() {
            *texts = take(texts).into_iter().map(|(id, text)| (place(id), text)).collect();
        }
        self.echoes = take(&mut self.echoes).into_iter().map(|(id, echo)| (place(id), echo)).collect();
        *self != before
    }

    pub fn upcoming<'w>(&self, world: &'w World, steps: usize) -> Option<&'w Quest> {
        let quests: Vec<&Quest> = world.quests().collect();
        let here = quests.iter().position(|quest| quest.id == self.at).unwrap_or(0);
        let start = (here + steps) % quests.len();
        quests[start..].iter().chain(&quests[..start]).copied().find(|quest| self.is_open(quest))
    }

    pub fn quest_at<'w>(&self, world: &'w World, place: &str) -> Option<&'w Quest> {
        match world.find(place)? {
            Spot::Quest(quest) => Some(quest),
            Spot::Region(region) => region.quests.iter().find(|quest| self.is_open(quest)).or(region.quests.first()),
        }
    }

    pub fn has_cleared(&self, region: &Region) -> bool {
        region.quests.iter().all(|quest| self.done.contains(&quest.id))
    }

    fn is_open(&self, quest: &Quest) -> bool {
        !self.done.contains(&quest.id)
    }

    pub fn wipe() {
        let _ = fs::remove_file(file());
    }

    fn missed_days(&self, today: u32) -> u32 {
        today.saturating_sub(self.day + 1)
    }

    fn forget_lost_streak(&mut self, today: u32) {
        if self.missed_days(today) > self.torches {
            self.streak = 0;
        }
    }

    pub fn win_on(&mut self, today: u32) -> Day {
        self.forget_lost_streak(today);
        let day = match today.saturating_sub(self.day) {
            _ if self.streak == 0 => Day::Fresh,
            0 => return Day::Same,
            1 => Day::Next,
            _ => {
                self.torches -= self.missed_days(today);
                Day::SavedByTorch
            }
        };
        self.streak = if day == Day::Fresh { 1 } else { self.streak + 1 };
        self.best_streak = self.best_streak.max(self.streak);
        self.day = today;
        day
    }

    pub fn earn_torch(&mut self) -> bool {
        let room = self.torches < MOST_TORCHES;
        self.torches += u32::from(room);
        room
    }

    pub fn claim_daily_bonus(&mut self, today: u32) -> bool {
        let fresh = self.bonus_day != today;
        self.bonus_day = today;
        fresh
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_save_survives_the_round_trip() {
        let mut save = Save { at: "l2_01_if_else".into(), xp: 1300, torches: 1, ..Save::default() };
        save.name = "Rusty the Third".into();
        save.done.insert("l1_01_hello".into());
        save.beasts.insert("E0382".into(), 4);
        save.echoes.insert("l1_07_boss".into(), Echo { level: 2, due: 20_800 });
        assert_eq!(Save::parse(&save.text()), save);
    }

    #[test]
    fn saves_from_the_first_release_still_load() {
        let old = "xp=1300\nday=20746\nstreak=1\nbest_streak=1\nbonus_day=20746\n\
            done=l1_01_hello\nquiz=l1_01_hello\nanswered=l1_01_hello\nachievement=first_blood\n";
        let save = Save::parse(old);
        assert_eq!((save.xp, save.day, save.streak), (1300, 20_746, 1));
        assert!(save.done.contains("l1_01_hello") && save.awards.contains("first_blood"));
    }

    #[test]
    fn a_save_follows_a_quest_to_its_new_number() {
        let world = crate::world::open().unwrap();
        let old = "at=l1_77_hello\nxp=50\ndone=l1_77_hello\nhint=l1_77_hello\nquiz=l1_77_hello\n\
            answered=l1_77_hello\nachievement=first_blood\nfirst_try=l1_77_hello\ntries=l1_77_hello 3\n\
            beast=E0382 4\necho=l1_77_hello 2 20800\n";
        let mut save = Save::parse(old);
        assert!(save.heal(world));
        assert_eq!(save, Save::parse(&old.replace("l1_77_hello", "l1_01_hello")));
        assert!(!save.heal(world));
    }

    #[test]
    fn a_monster_is_tame_after_three_quests() {
        let mut save = Save::parse("beaten=E0382 l1_a\nbeaten=E0382 l1_b\nbeaten=E0308 l1_a\n");
        assert!(save.friend().is_none() && !save.is_tame("E0382"));
        save.beaten.insert("E0382 l1_c".into());
        assert_eq!((save.friend(), save.times_beaten("E0308")), (Some("E0382"), 1));
    }

    #[test]
    fn broken_lines_are_skipped() {
        let save = Save::parse("xp=lots\nnonsense\necho=only_an_id\nbeast=E0382\nfuture_key=1\n");
        assert_eq!(save, Save::default());
    }

    #[test]
    fn the_next_quest_is_the_first_open_one() {
        let world = crate::world::open().unwrap();
        let mut save = Save::default();
        save.done.insert("l1_01_hello".into());
        let next = |save: &Save, steps| save.upcoming(world, steps).unwrap().id.clone();
        assert_eq!(next(&save, 0), "l1_02_variables");
        save.at = "l1_03_mutability".into();
        assert_eq!((next(&save, 0), next(&save, 1)), ("l1_03_mutability".into(), "l1_04_types".into()));
        let there = |place| save.quest_at(world, place).map(|quest| quest.id.as_str());
        assert_eq!((there("1"), there("1-1"), there("99")), (Some("l1_02_variables"), Some("l1_01_hello"), None));
    }

    #[test]
    fn streaks_need_a_win_every_day() {
        let mut save = Save::default();
        assert_eq!(save.win_on(100), Day::Fresh);
        assert_eq!(save.win_on(100), Day::Same);
        assert_eq!(save.win_on(101), Day::Next);
        assert_eq!(save.win_on(105), Day::Fresh);
        assert_eq!((save.streak, save.best_streak), (1, 2));
    }

    #[test]
    fn a_torch_covers_a_missed_day() {
        let mut save = Save { day: 100, streak: 6, torches: 1, ..Save::default() };
        assert_eq!(save.win_on(102), Day::SavedByTorch);
        assert_eq!((save.streak, save.torches), (7, 0));
        assert_eq!(save.win_on(104), Day::Fresh);
    }

    #[test]
    fn a_streak_ends_when_the_torches_run_out() {
        let mut save = Save { day: 100, streak: 6, torches: 1, ..Save::default() };
        save.forget_lost_streak(102);
        assert_eq!(save.streak, 6);
        save.forget_lost_streak(103);
        assert_eq!((save.streak, save.torches), (0, 1));
    }

    #[test]
    fn torches_have_a_limit() {
        let mut save = Save::default();
        let earned = (0..5).filter(|_| save.earn_torch()).count();
        assert_eq!(earned, MOST_TORCHES as usize);
    }
}
