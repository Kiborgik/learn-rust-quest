use super::commands::Step;
use super::input::Heard;
use super::reset::{CANCELLED, ask_yes, full_reset, is_yes, print_reset_warning, report_reset};
use super::visit::Visit;
use super::{Flow, Game};
use crate::check;
use crate::files;
use crate::history;
use crate::parallel::alongside;
use crate::player::{Challenge, Event, HINT_PATIENCE, Save, What};
use crate::scene::Clock;
use crate::ui::*;
use crate::view::{self, Turn};
use crate::world::Quest;
use std::cmp::Ordering;
use std::time::Duration;
use std::{fs, thread};

const POLL: Duration = Duration::from_millis(if cfg!(test) { 20 } else { 400 });
const SETTLE: Duration = Duration::from_millis(if cfg!(test) { 20 } else { 150 });
const LONG_DAY: Duration = Duration::from_mins(50);
const LONG_VISIT: Duration = Duration::from_mins(20);
const LONG_FIGHT: u32 = 8;
const ASK: &str = "Ask";

impl Game {
    pub(super) fn play(&mut self, quest: &'static Quest) -> Flow {
        self.save.at = quest.id.clone();
        self.store();
        let mut visit = Visit::new(self.world, quest);
        if !self.is_guest
            && let Some(show) = view::entrance(self.world, &self.save, quest)
        {
            self.present(&show);
            if self.pause().is_none() {
                return Flow::Quit;
            }
        }
        if self.prepare(quest).is_none() {
            return Flow::Quit;
        }
        self.facts(&visit).lesson();
        self.look(&mut visit, "Looking at your file");
        self.tell(Event::new(What::First));
        self.remember(&mut visit);
        if visit.is_won() && !self.save.done.contains(&quest.id) {
            return self.win(&mut visit);
        }
        if let Some(report) = visit.report() {
            view::status(report);
            view::voice(&self.voice);
        }
        self.prompt(&visit);
        loop {
            let step = match self.input.within(POLL) {
                Heard::Line(line) => {
                    signal(Signal::Clear);
                    self.obey(&mut visit, &line)
                }
                Heard::Nothing if visit.has_changes() => {
                    thread::sleep(SETTLE);
                    Step::Check
                }
                Heard::Nothing => continue,
                Heard::Closed => Step::Leave(Flow::Quit),
            };
            match step {
                Step::Wait => self.prompt(&visit),
                Step::Leave(flow) => return flow,
                Step::Check => {
                    if let Some(flow) = self.fight(&mut visit) {
                        return flow;
                    }
                }
            }
        }
    }

    pub(super) fn facts<'a>(&'a self, visit: &'a Visit) -> view::Fight<'a> {
        let state = |(report, hp): &'a (check::Report, check::Hp)| view::State { report, hp };
        view::Fight {
            world: self.world,
            save: &self.save,
            quest: visit.quest,
            tries: self.tries(visit.quest),
            hints: visit.hints,
            turn: visit.turn,
            heat: self.heat,
            known: visit.known.as_ref(),
            is_first_meeting: visit.is_first_meeting,
            asked: visit.asked,
            voice: &self.voice,
            race: visit.race.as_ref(),
            before: visit.before.as_ref().map(state),
            now: visit.now.as_ref().map(state),
        }
    }

    pub(super) fn sing(&self, tune: &str) {
        let notes = self.world.tunes.get(tune).filter(|_| self.save.sound > 0);
        if let Some(Ok(tune)) = notes.map(|notes| notes.parse::<Tune>()) {
            tune.play();
        }
    }

    fn warm_up(&mut self, visit: &Visit) {
        let (Some((before, _)), Some((now, _))) = (&visit.before, &visit.now) else { return };
        if visit.turn != Turn::Saved {
            return;
        }
        let step = before.distance().cmp(&now.distance());
        self.heat = match step {
            Ordering::Greater => self.heat + 1,
            Ordering::Equal => self.heat,
            Ordering::Less => 0,
        };
        set_fever(self.heat >= view::FEVER);
        self.tell(Event::new(match step {
            Ordering::Greater if self.heat == view::FEVER => What::Fever,
            Ordering::Greater => What::Better,
            Ordering::Equal => What::Same,
            Ordering::Less => What::Worse,
        }));
    }

    fn ask_back(&self, visit: &Visit, foe: Option<&String>) -> Option<&'static str> {
        let tries = self.tries(visit.quest);
        let is_stuck = visit.hints == 0 && tries > 0 && tries.is_multiple_of(HINT_PATIENCE);
        let turn = (tries / HINT_PATIENCE) as usize;
        let own =
            foe.map(|code| format!("{ASK} {code}")).filter(|kind| turn == 1 && self.world.words.contains_key(kind));
        (is_stuck && visit.turn == Turn::Saved && !self.is_guest)
            .then(|| self.world.say(own.as_deref().unwrap_or(ASK), turn))
    }

    pub(super) fn keep_answer(&mut self, visit: &mut Visit, words: &str) -> Step {
        visit.asked = None;
        self.save.notes.insert(visit.quest.id.clone(), words.trim().to_string());
        self.store();
        self.voice = self.world.say("Thanks", words.len()).to_string();
        view::voice(&self.voice);
        Step::Wait
    }

    fn needs_rest(&self, visit: &Visit) -> bool {
        let is_long = self.tries(visit.quest) >= LONG_FIGHT && visit.since.elapsed() >= LONG_VISIT;
        self.awake.elapsed() >= LONG_DAY || (is_long && self.awake.elapsed() >= LONG_VISIT)
    }

    pub(super) fn present(&self, show: &view::Show) {
        self.present_until(show, &|| false);
    }

    fn present_until(&self, show: &view::Show, is_old: &dyn Fn() -> bool) {
        self.sing(show.tune);
        self.roll(&*show.film, show.stage, is_old);
    }

    pub(super) fn roll(&self, film: &dyn Film, stage: Option<Stage>, is_old: &dyn Fn() -> bool) {
        play(film, stage, &|| self.input.is_waiting() || is_old());
        self.input.forget_enter();
    }

    pub(super) fn pause(&self) -> Option<()> {
        view::press_enter("to go on");
        self.input.enter()
    }

    fn look(&self, visit: &mut Visit, doing: &str) {
        let quest = visit.quest;
        window_title(&format!("⚙ {} · Rust Quest", quest.code));
        signal(Signal::Busy);
        let slow = if quest.package.is_some() { " (the first build downloads its crates)" } else { "" };
        let stage = visit.stage.filter(|stage| stage.up().is_some());
        if stage.is_none() {
            out!("  {}", soft(format!("⚙ {doing}...{slow}")));
            flush();
        }
        let (world, clock) = (self.world, Clock::default());
        let check = || check::check(world, quest, &clock.runs);
        let mut line = 0;
        let report = alongside(check, |busy| {
            let film = stage.map(|stage| self.facts(visit).run(&clock, stage, 0, false));
            match film {
                Some(film) => line = film.line_at(play_while(&film, stage, busy)),
                None => _ = play_while(&Blank, None, busy),
            }
        });
        visit.learn(report);
        if let Some(stage) = stage {
            let film = self.facts(visit).run(&clock, stage, line, true);
            self.roll(&film, Some(stage), &|| visit.has_changes());
        }
        window_title(&format!("{} {} · Rust Quest", if visit.is_won() { "✔" } else { "✘" }, quest.code));
        signal(if visit.is_won() { Signal::Good } else { Signal::Bad });
    }

    fn fight(&mut self, visit: &mut Visit) -> Option<Flow> {
        let quest = visit.quest;
        if visit.accept_changes() {
            *self.save.tries.entry(quest.id.clone()).or_default() += 1;
            visit.turn = Turn::Saved;
        }
        let tries = self.tries(quest);
        if !plain() && visit.stage.and_then(Stage::up).is_none() {
            visit.stage = self.facts(visit).result(true).stage;
        }
        self.look(visit, &format!("Checking, try {}", tries.max(1)));
        self.warm_up(visit);
        self.watch_the_oath(quest);
        self.remember(visit);
        if visit.is_won() {
            let film = visit.stage.and_then(|stage| self.facts(visit).finish(stage));
            if let Some(film) = film {
                self.sing(if quest.boss { "fallen" } else { "beaten" });
                self.roll(&*film, visit.stage, &|| visit.has_changes());
            }
            return Some(self.win(visit));
        }
        let foe = visit.report().and_then(|report| report.monster(self.world)).map(String::from);
        visit.is_first_meeting =
            !self.is_guest && foe.as_ref().is_some_and(|code| !self.save.beasts.contains_key(code));
        visit.asked = self.ask_back(visit, foe.as_ref());
        visit.known = foe.as_ref().and_then(|code| history::known(code, &quest.id));
        let now = visit.report()?;
        let code = fs::read_to_string(files::exercises().join(&quest.open)).unwrap_or_default();
        if let Some(show) = view::disaster(now, &code, visit.stage, &mut self.disasters) {
            self.present_until(&show, &|| visit.has_changes());
        }
        let mut met: Vec<&str> = now.codes();
        met.extend(now.monster(self.world).filter(|code| !met.contains(code)));
        for code in met {
            *self.save.beasts.entry(code.to_string()).or_default() += 1;
        }
        self.store();
        let show = self.facts(visit).result(false);
        self.present_until(&show, &|| visit.has_changes());
        visit.stage = show.stage;
        if tries >= HINT_PATIENCE && visit.hints == 0 {
            say(2, view::STUCK, you);
        }
        if self.needs_rest(visit) {
            say(2, view::TIRED, gold);
        }
        self.prompt(visit);
        visit.turn = Turn::Again;
        None
    }

    fn tries(&self, quest: &Quest) -> u32 {
        self.save.tries.get(&quest.id).copied().unwrap_or(0)
    }

    pub(super) fn show_hint(&mut self, visit: &mut Visit, _: &str) -> Step {
        let quest = visit.quest;
        if visit.hints == quest.brief.hints.len() {
            say(2, "That was the last hint. Type **s** to see our solution.", soft);
            return Step::Wait;
        }
        visit.hints += 1;
        visit.helped = true;
        view::hint(quest, visit.hints);
        if !self.save.done.contains(&quest.id) {
            self.save.hinted.insert(quest.id.clone());
            self.watch_the_oath(quest);
            self.store();
        }
        Step::Wait
    }

    pub(super) fn hints_left(&self, visit: &Visit) -> Option<String> {
        let left = visit.quest.brief.hints.len() - visit.hints;
        (left > 0).then(|| format!("({left})"))
    }

    pub(super) fn has_code(&self, visit: &Visit) -> Option<String> {
        visit.report().filter(|report| !report.codes().is_empty()).map(|_| String::new())
    }

    pub(super) fn may_look(&self, visit: &Visit) -> Option<String> {
        let is_open = visit.hints == visit.quest.brief.hints.len() || self.save.done.contains(&visit.quest.id);
        is_open.then(String::new)
    }

    pub(super) fn travel(&mut self, _: &mut Visit, place: &str) -> Step {
        if let Some(challenge) = Challenge::read(place) {
            return self.accept(&challenge);
        }
        match self.save.quest_at(self.world, place) {
            Some(quest) => Step::Leave(Flow::Go(quest)),
            None => {
                say(
                    2,
                    "There is no such place. Try `go 3-2`, `go 9` or `go traits`. The map shows every region.",
                    gold,
                );
                Step::Wait
            }
        }
    }

    pub(super) fn restore(&mut self, visit: &mut Visit, _: &str) -> Step {
        let quest = visit.quest;
        out!();
        if quest.is_staged() {
            say(2, &format!("**RESTORE** puts back the original `exercises/{}`.", quest.open), gold);
            say(2, "If this file also has your code from other quests, that code goes, too.", gold);
        } else {
            say(2, "**RESTORE** replaces the files of this quest with the original ones.", gold);
        }
        say(2, &format!("Your version is saved in `{}/` first.", files::BACKUP), soft);
        ask_yes();
        let Some(answer) = self.input.line() else { return Step::Leave(Flow::Quit) };
        if !is_yes(&answer) {
            say(2, CANCELLED, good);
            return Step::Wait;
        }
        self.start_fresh(quest)
    }

    pub(super) fn start_fresh(&self, quest: &'static Quest) -> Step {
        match files::restore(self.world, quest) {
            Ok(_) => Step::Leave(Flow::Go(quest)),
            Err(e) => {
                say(2, &format!("Restore failed: {e}"), bad);
                Step::Wait
            }
        }
    }

    pub(super) fn reset(&mut self, _: &mut Visit, _: &str) -> Step {
        print_reset_warning(self.world, &self.save);
        let Some(answer) = self.input.line() else { return Step::Leave(Flow::Quit) };
        if !is_yes(&answer) {
            say(2, CANCELLED, good);
        } else if report_reset(full_reset(self.world)) {
            self.start_over(Save::default());
            view::press_enter("to start from the first quest");
            let _ = self.input.enter();
            return Step::Leave(Flow::Next);
        }
        Step::Wait
    }
}
