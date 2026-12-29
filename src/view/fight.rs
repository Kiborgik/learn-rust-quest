use super::hud::{self, open_file, page_link, title};
use super::lines::several;
use super::moments::Show;
use super::prepare::equipment;
use super::race::race;
use super::show::story;
use super::verdict;
use super::win::goal;
use crate::ansi::strip;
use crate::check::{self, Hp, Place, Report, Verdict};
use crate::files;
use crate::history::{Fix, Race};
use crate::player::{RANKS, Save, rank_index};
use crate::scene::{Act, Blow, Boss, Clock, Duel, End, Fighter, Meter, Run, Story};
use crate::ui::*;
use crate::world::{Beast, Drawing, Goal, Quest, World, width};
use std::cmp::Ordering;
use std::fs;

const YOU: &str = "You";
const CRAB: &str = "🦀";
const POOF: &str = "poof";
const ROOM: usize = 72;
pub const FEVER: u32 = 3;
const ROUNDS: usize = 12;
const NORMAL: [Shot; 2] = [Shot::BIG, Shot::SMALL];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Turn {
    First,
    Again,
    Saved,
}

#[derive(Clone, Copy)]
pub struct State<'a> {
    pub report: &'a Report,
    pub hp: &'a Hp,
}

pub struct Fight<'a> {
    pub world: &'a World,
    pub save: &'a Save,
    pub quest: &'a Quest,
    pub tries: u32,
    pub hints: usize,
    pub turn: Turn,
    pub heat: u32,
    pub known: Option<&'a Fix>,
    pub is_first_meeting: bool,
    pub asked: Option<&'a str>,
    pub voice: &'a str,
    pub race: Option<&'a Race>,
    pub before: Option<State<'a>>,
    pub now: Option<State<'a>>,
}

impl Fight<'_> {
    fn crab(&self, mood: &str) -> Fighter {
        let art = &self.world.art;
        let xp = self.save.xp;
        let index = rank_index(xp);
        let base = RANKS[index].xp;
        let done = xp - base;
        let total = RANKS.get(index + 1).map_or(done, |next| next.xp - base);
        Fighter {
            name: Some(self.save.name.clone()).filter(|name| !name.is_empty()).unwrap_or(YOU.to_string()),
            mini: CRAB.to_string(),
            drawing: art.crab(&art.look(xp, &self.save.hat), mood, 0),
            meter: Meter { before: done, left: done, total, label: format!("{xp} XP") },
            role: Role::You,
        }
    }

    fn beast(&self, state: State) -> Option<&Beast> {
        Some(self.world.monster(state.report.monster(self.world)?))
    }

    fn foe(&self, state: State, before: u32) -> Option<Fighter> {
        let beast = self.beast(state)?;
        let hp = state.hp;
        Some(Fighter {
            name: beast.name.clone(),
            mini: beast.face.mini(),
            drawing: self.world.art.monster(&beast.face),
            meter: Meter {
                before: before.max(hp.left),
                left: hp.left,
                total: hp.total,
                label: several(hp.left, &hp.unit),
            },
            role: Role::Foe,
        })
    }

    fn duels(&self, room: usize, size: Size) -> Option<Vec<Box<dyn Film>>> {
        let duel = self.duel(room, size)?;
        let rounds: Vec<bool> = self.now?.report.rounds.iter().copied().take(ROUNDS).collect();
        if self.turn != Turn::Saved || rounds.is_empty() {
            return Some(vec![Box::new(duel)]);
        }
        let more = self.now?.report.rounds.len() - rounds.len();
        let shout = if more > 0 { format!("+{more}") } else { duel.shout.clone() };
        let meter = Meter { before: duel.foe.meter.total, ..duel.foe.meter.clone() };
        let fresh = Fighter { meter: Meter { left: meter.total, ..meter.clone() }, ..duel.foe.clone() };
        let foe = Fighter { meter, ..duel.foe.clone() };
        let battle = Duel::new(duel.crab.clone(), foe, Blow::Battle(rounds), &shout, room, size).with(self.friend());
        match duel.blow {
            Blow::Beaten { .. } => {
                let beaten = Duel::new(duel.crab, fresh, duel.blow, &duel.shout, room, size);
                Some(vec![Box::new(beaten), Box::new(battle)])
            }
            _ => Some(vec![Box::new(battle)]),
        }
    }

    pub fn finish(&self, stage: Stage) -> Option<Box<dyn Film>> {
        let (before, now) = (self.before?, self.now?);
        if self.quest.boss {
            let boss = self.boss(stage.room, stage.size)?;
            let falls = Boss { act: Act::Falls, shout: String::new(), ..boss };
            return Some(Box::new(Held(Box::new(falls), GLANCE)));
        }
        let rounds: Vec<bool> = now.report.rounds.iter().copied().take(ROUNDS).collect();
        let foe = self.foe(before, before.hp.left).filter(|_| !rounds.is_empty())?;
        let total = now.report.rounds.len() as u32;
        let foe = Fighter { meter: Meter { before: total, left: 0, total, label: "0 tests".into() }, ..foe };
        let battle = Duel::new(self.crab("happy"), foe, Blow::Battle(rounds), "", stage.room, stage.size);
        Some(Box::new(Held(Box::new(battle), GLANCE)))
    }

    fn story(&self, room: usize, size: Size) -> Option<Story> {
        let report = self.now?.report;
        let note = *report.errors().first().filter(|_| self.is_first_meeting && size == Size::Big)?;
        story(self.world, note.code(self.world), &strip(&note.text), room)
    }

    fn step(&self) -> Ordering {
        let (Some(before), Some(now)) = (self.before, self.now) else { return Ordering::Equal };
        before.report.distance().cmp(&now.report.distance())
    }

    fn tune(&self) -> &'static str {
        match (self.turn, self.step()) {
            (Turn::First | Turn::Again, _) => "",
            (Turn::Saved, Ordering::Greater) if self.heat == FEVER => "fever",
            (Turn::Saved, Ordering::Greater) => "hit",
            (Turn::Saved, Ordering::Equal) => "block",
            (Turn::Saved, Ordering::Less) => "hurt",
        }
    }

    fn duel(&self, room: usize, size: Size) -> Option<Duel> {
        let now = self.now?;
        let last = self.before.filter(|before| before.hp.unit == now.hp.unit);
        let foe = self.foe(now, last.map_or(now.hp.left, |before| before.hp.left))?;
        let old = self.before.and_then(|before| self.foe(before, before.hp.left));
        let is_new = old.as_ref().is_some_and(|old| old.name != foe.name);
        let (mood, blow, shout) = match (self.turn, self.step(), old) {
            (Turn::First, ..) => ("calm", Blow::Arrives, ""),
            (Turn::Again, ..) => ("calm", Blow::Calm, ""),
            (Turn::Saved, Ordering::Greater, Some(old)) if is_new => {
                let poof = self.world.art.prop(POOF, 0).to_vec();
                ("happy", Blow::Beaten { old: Box::new(old), poof }, "⚔ BEATEN!")
            }
            (Turn::Saved, Ordering::Greater, _) if self.heat == FEVER => ("proud", Blow::Hit, "FEVER!"),
            (Turn::Saved, Ordering::Greater, _) => ("happy", Blow::Hit, "⚔ HIT!"),
            (Turn::Saved, Ordering::Equal, _) => ("calm", Blow::Blocked, "BLOCKED"),
            (Turn::Saved, Ordering::Less, _) => ("hurt", Blow::Ouch, "OUCH!"),
        };
        let is_hit = matches!(blow, Blow::Hit);
        let drawing = if is_hit { self.world.art.monster(&self.beast(now)?.face.hurt()) } else { foe.drawing };
        let foe = Fighter { drawing, ..foe };
        Some(Duel::new(self.crab(mood), foe, blow, shout, room, size).with(self.friend()))
    }

    fn friend(&self) -> String {
        let friend = self.save.friend().map(|code| self.world.monster(code).face.tame().mini());
        friend.unwrap_or_default()
    }

    fn art(&self) -> Drawing {
        self.quest.brief.art.iter().flat_map(|art| art.lines().map(String::from)).collect()
    }

    fn boss(&self, room: usize, size: Size) -> Option<Boss> {
        let hp = self.now?.hp;
        let before = self.before.map_or(hp.left, |before| before.hp.left);
        let lost = before.saturating_sub(hp.left);
        let (act, shout) = match self.turn {
            Turn::First => (Act::Comes, String::new()),
            Turn::Again => (Act::Calm, String::new()),
            Turn::Saved if hp.left > before => (Act::Strikes, "OUCH!".to_string()),
            Turn::Saved if lost == 0 => (Act::Calm, "BLOCKED".to_string()),
            Turn::Saved if hp.left == 1 => (Act::Hit, "One more hit!".to_string()),
            Turn::Saved if before * 2 > hp.total && hp.left * 2 <= hp.total => {
                (Act::Hit, format!("⚔ -{lost} It is weak now!"))
            }
            Turn::Saved => (Act::Hit, format!("⚔ HIT! -{lost}")),
        };
        let label = format!("{}/{} {}", hp.left, hp.total, hp.unit);
        let meter = Meter { before: before.max(hp.left), left: hp.left, total: hp.total, label };
        Some(Boss { art: self.art(), name: self.quest.brief.title.clone(), meter, act, shout, size, room })
    }

    fn film(&self, room: usize, size: Size, is_still: bool) -> Option<Box<dyn Film>> {
        let film: Box<dyn Film> = match self.quest.boss {
            true => Box::new(self.boss(room, size)?),
            false => Box::new(Sequence(self.duels(room, size)?)),
        };
        let film = match self.story(room, size) {
            Some(story) => Box::new(Sequence(vec![Box::new(story), film])),
            None => film,
        };
        Some(if is_still { Box::new(Still(film)) } else { film })
    }

    fn card(&self, shot: Shot, is_still: bool) {
        self.title(&if self.tries > 0 { format!("try {}", self.tries) } else { String::new() });
        if shot.size == Size::Big {
            out!();
        }
        if let Some(film) = self.film(cols(), shot.size, is_still) {
            stage(&*film, shot);
        }
        if self.turn == Turn::Saved {
            super::voice(self.voice);
        }
        self.race.into_iter().for_each(race);
        if self.quest.boss {
            equipment(self.save, self.world.region_of(self.quest), self.quest);
        }
        if !plain() && !self.is_about_the_picture(shot) {
            out!();
            self.task();
        }
        for number in 1..=self.hints {
            hud::hint(self.quest, number);
        }
    }

    fn is_about_the_picture(&self, shot: Shot) -> bool {
        self.quest.boss && shot.size == Size::Big
    }

    fn title(&self, note: &str) {
        title(self.quest, note);
        out!("  {}", hud::path(self.world.region_of(self.quest), self.save, &self.quest.id));
    }

    fn task(&self) {
        heading("YOUR TASK");
        print_blocks(&self.quest.brief.task, 2);
        out!();
        let wanted = &self.quest.brief.settings.golden;
        if *wanted != Goal::Short {
            say_after(2, "★ ", gold, &format!("Golden goal: {}", goal(wanted)), soft);
            out!();
        }
        open_file(self.quest);
        page_link(self.quest);
        hud::improved(self.world, self.quest);
    }

    pub fn result(&self, is_still: bool) -> Show {
        let boss = [Shot::BIG, Shot::SHORT, Shot::SMALL];
        let (shots, left) = if self.quest.boss { (&boss[..], width(&self.art()) + 2) } else { (&NORMAL[..], 0) };
        let stage = page(shots, &|shot| {
            hud::top(self.world, self.save, self.quest);
            pair_at(left, || self.card(shot, is_still), || self.details(shot));
        });
        let film = stage.and_then(|stage| self.film(stage.room, stage.size, is_still));
        let tune = if is_still { "" } else { self.tune() };
        Show { stage: stage.filter(|_| film.is_some()), film: film.unwrap_or_else(|| Box::new(Blank)), tune }
    }

    pub fn run<'c>(&self, clock: &'c Clock, stage: Stage, start: usize, is_over: bool) -> Run<'c> {
        let now = self.now.filter(|_| is_over);
        let place = now.and_then(|now| now.report.errors().first()?.place());
        let mini = || self.now.and_then(|now| self.beast(now)).map_or(String::new(), |beast| beast.face.mini());
        let end = now.map(|now| match &now.report.verdict {
            Verdict::Passed { .. } => End::Flag,
            Verdict::TooSlow { .. } => End::Bites,
            Verdict::WontBuild { .. } => End::Error {
                line: place.as_ref().map_or(1, |place| place.line),
                mini: mini(),
                code: now.report.codes().first().map_or(String::new(), |code| code.to_string()),
            },
            _ => End::Blocked { mini: mini() },
        });
        let art = &self.world.art;
        Run {
            code: self.code(place.as_ref()),
            problems: self.now.map_or(1, |now| now.hp.left as usize),
            sun: art.prop("sun", 0).to_vec(),
            cloud: art.prop("cloud", 0).to_vec(),
            clock,
            limit: check::limit(self.quest),
            start,
            end,
            room: stage.room.min(ROOM),
            rows: stage.rows,
        }
    }

    fn code(&self, place: Option<&Place>) -> Vec<String> {
        let folder = files::exercises();
        let package = self.quest.package.as_deref().unwrap_or_default();
        let named = place.into_iter().flat_map(|place| {
            [files::home().join(&place.file), folder.join(&place.file), folder.join(package).join(&place.file)]
        });
        let mut paths = named.chain([folder.join(&self.quest.open)]);
        let text = paths.find_map(|path| fs::read_to_string(path).ok()).unwrap_or_default();
        let lines: Vec<String> = text.lines().map(String::from).collect();
        let own = files::own_code(&text).lines().count();
        let needed = place.map_or(0, |place| place.line);
        lines[..own.max(needed).min(lines.len())].to_vec()
    }

    fn details(&self, shot: Shot) {
        let Some(now) = self.now else { return };
        if let Some(before) = self.before.filter(|_| self.turn == Turn::Saved) {
            verdict::progress(before.report, now.report);
        }
        verdict::verdict(self.world, now.report, self.tries);
        if let Some(beast) = self.beast(now) {
            verdict::monster(self.save, beast, now.report);
        }
        if let Some(fix) = self.known {
            verdict::known(self.world, self.save, fix);
        }
        if let Some(question) = self.asked {
            out!();
            heading(&format!("{} ASKS", self.save.crab_name().to_uppercase()));
            say(2, question, as_is);
            say(2, "Type your answer as a sentence. Saying it often shows the bug.", soft);
        }
        if self.is_about_the_picture(shot) {
            out!();
            match shot.is_short {
                true => say(0, "Type **b** to read the task again.", soft),
                false => self.task(),
            }
        }
    }

    pub fn lesson(&self) {
        page(&NORMAL, &|_| {
            hud::top(self.world, self.save, self.quest);
            spread(|| {
                self.title("");
                out!();
                say(2, &self.quest.brief.story, soft);
                if !self.quest.brief.lesson.is_empty() {
                    out!();
                    print_blocks(&self.quest.brief.lesson, 2);
                }
                out!();
                together(|| self.task());
            });
        });
    }
}
