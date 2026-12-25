use super::commands::{self, Action, print_commands, prompt};
use super::input::Heard;
use super::reset::{CANCELLED, ask_yes, full_reset, is_yes, print_reset_warning, report_reset};
use super::visit::Visit;
use super::{Flow, Game};
use crate::check;
use crate::files;
use crate::player::{HINT_PATIENCE, Save};
use crate::ui::*;
use crate::view;
use crate::world::Quest;
use std::thread;
use std::time::Duration;

const POLL: Duration = Duration::from_millis(400);
const SETTLE: Duration = Duration::from_millis(150);

enum Step {
    Check,
    Wait,
    Leave(Flow),
}

impl Game {
    pub(super) fn play(&mut self, quest: &'static Quest) -> Flow {
        self.save.at = quest.id.clone();
        self.store();
        let mut visit = Visit::new(self.world, quest);
        self.fresh_page();
        view::entrance(self.world, &self.save, quest);
        view::brief(self.world, &self.save, quest);
        self.look(&mut visit, "Looking at your file");
        if visit.last.as_ref().is_some_and(|r| r.passed()) && !self.save.done.contains(&quest.id) {
            return self.win(&visit);
        }
        if let Some(report) = &visit.last {
            view::status(report);
        }
        self.prompt(&visit);
        loop {
            let step = match self.input.within(POLL) {
                Heard::Line(line) => self.obey(&mut visit, &line),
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

    fn look(&self, visit: &mut Visit, doing: &str) -> Option<check::Report> {
        let quest = visit.quest;
        window_title(&format!("⚙ {} · Rust Quest", quest.code));
        let slow = if quest.package.is_some() { " (the first build downloads its crates)" } else { "" };
        println!("  {}", dim(format!("⚙ {doing}...{slow}")));
        flush();
        let before = visit.learn(check::check(self.world, quest));
        let won = visit.last.as_ref().is_some_and(|r| r.passed());
        window_title(&format!("{} {} · Rust Quest", if won { "✔" } else { "✘" }, quest.code));
        before
    }

    fn fight(&mut self, visit: &mut Visit) -> Option<Flow> {
        let quest = visit.quest;
        if visit.accept_changes() {
            *self.save.tries.entry(quest.id.clone()).or_default() += 1;
        }
        let tries = self.tries(quest);
        self.fresh_page();
        view::card(self.world, &self.save, quest, visit.hints);
        let before = self.look(visit, &format!("Checking, try {}", tries.max(1)));
        let now = visit.last.as_ref()?;
        if now.passed() {
            return Some(self.win(visit));
        }
        for code in now.codes() {
            *self.save.beasts.entry(code.to_string()).or_default() += 1;
        }
        self.store();
        view::verdict(now, tries);
        if let Some(before) = &before {
            view::progress(before, now);
        }
        view::beasts(self.world, &self.save, &now.codes());
        match &visit.hp {
            Some(hp) => view::boss_hp(hp),
            None => view::test_meter(now),
        }
        if tries >= HINT_PATIENCE && visit.hints == 0 {
            println!();
            say(2, view::STUCK, cyan);
        }
        self.prompt(visit);
        None
    }

    fn tries(&self, quest: &Quest) -> u32 {
        self.save.tries.get(&quest.id).copied().unwrap_or(0)
    }

    fn prompt(&self, visit: &Visit) {
        let left = visit.quest.brief.hints.len() - visit.hints;
        let has_code = visit.last.as_ref().is_some_and(|r| !r.codes().is_empty());
        prompt(|action| match action {
            Action::Hint if left == 0 => None,
            Action::Hint => Some(format!("({left})")),
            Action::Explain if !has_code => None,
            Action::Solution if !self.may_look(visit) => None,
            _ => Some(String::new()),
        });
    }

    fn obey(&mut self, visit: &mut Visit, line: &str) -> Step {
        let Some((action, rest)) = commands::parse(line) else {
            say(2, &format!("I don't know `{}`. Type ? for the list of commands.", line.trim()), yellow);
            return Step::Wait;
        };
        match action {
            Action::Check => return Step::Check,
            Action::Quit => return Step::Leave(Flow::Quit),
            Action::Skip => return Step::Leave(Flow::Skip),
            Action::Go => return self.travel(&rest),
            Action::Restore => return self.restore(visit),
            Action::Reset => return self.reset(),
            Action::Hint => self.hint(visit),
            Action::Solution if self.may_look(visit) => {
                visit.helped = true;
                view::solution(visit.quest);
            }
            Action::Solution => say(2, "You can see it after the last hint, or after you win.", dim),
            Action::Help => {
                println!();
                print_commands();
            }
            Action::Explain => {
                let codes = visit.last.as_ref().map(|r| r.codes()).unwrap_or_default();
                view::explain(&codes);
            }
            Action::Brief => {
                self.fresh_page();
                view::brief(self.world, &self.save, visit.quest);
            }
            Action::Map => {
                self.fresh_page();
                view::map(self.world, &self.save, Some(self.world.region_of(visit.quest)));
            }
            Action::Beasts => {
                self.fresh_page();
                view::bestiary(self.world, &self.save);
            }
            Action::Echo => {
                if self.echoes().is_none() {
                    return Step::Leave(Flow::Quit);
                }
            }
        }
        Step::Wait
    }

    fn hint(&mut self, visit: &mut Visit) {
        let quest = visit.quest;
        if visit.hints == quest.brief.hints.len() {
            return say(2, "That was the last hint. Type **s** to see our solution.", dim);
        }
        visit.hints += 1;
        visit.helped = true;
        view::hint(quest, visit.hints);
        if !self.save.done.contains(&quest.id) {
            self.save.hinted.insert(quest.id.clone());
            self.store();
        }
    }

    fn may_look(&self, visit: &Visit) -> bool {
        visit.hints == visit.quest.brief.hints.len() || self.save.done.contains(&visit.quest.id)
    }

    fn travel(&self, place: &str) -> Step {
        match self.save.quest_at(self.world, place) {
            Some(quest) => Step::Leave(Flow::Go(quest)),
            None => {
                say(
                    2,
                    "There is no such place. Try `go 3-2`, `go 9` or `go traits`. The map shows every region.",
                    yellow,
                );
                Step::Wait
            }
        }
    }

    fn restore(&mut self, visit: &mut Visit) -> Step {
        let quest = visit.quest;
        println!();
        if quest.is_staged() {
            say(2, &format!("**RESTORE** puts back the original `exercises/{}`.", quest.open), yellow);
            say(2, "If this file also has your code from other quests, that code goes, too.", yellow);
        } else {
            say(2, "**RESTORE** replaces the files of this quest with the original ones.", yellow);
        }
        say(2, &format!("Your version is saved in `{}/` first.", files::BACKUP), dim);
        ask_yes();
        let Some(answer) = self.input.line() else { return Step::Leave(Flow::Quit) };
        if !is_yes(&answer) {
            say(2, CANCELLED, green);
            return Step::Wait;
        }
        match files::restore(self.world, quest) {
            Ok(_) => Step::Leave(Flow::Go(quest)),
            Err(e) => {
                say(2, &format!("Restore failed: {e}"), red);
                Step::Wait
            }
        }
    }

    fn reset(&mut self) -> Step {
        print_reset_warning(self.world, &self.save);
        let Some(answer) = self.input.line() else { return Step::Leave(Flow::Quit) };
        if !is_yes(&answer) {
            say(2, CANCELLED, green);
        } else if report_reset(full_reset(self.world)) {
            self.start_over(Save::default());
            view::press_enter("to start from the first quest");
            let _ = self.input.line();
            return Step::Leave(Flow::Next);
        }
        Step::Wait
    }
}
