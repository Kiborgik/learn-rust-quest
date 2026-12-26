use super::commands::Step;
use super::visit::Visit;
use super::{Flow, Game};
use crate::files;
use crate::history::{self, Shot};
use crate::player::{Challenge, Event, What};
use crate::ui::{gold, say, soft};
use crate::view;
use crate::world::Quest;

impl Game {
    pub(super) fn remember(&mut self, visit: &mut Visit) {
        let quest = visit.quest;
        let Some(report) = visit.report() else { return };
        let shot = Shot::take(self.world, quest, report);
        if let Some(before) = history::shots(quest).pop()
            && shot.distance < before.distance
        {
            for code in before.codes.iter().filter(|code| !shot.codes.contains(code)) {
                self.beat(code, quest);
                if !self.is_guest
                    && let Some(fix) = history::fix(code, &quest.id, &before, &shot)
                {
                    let _ = history::keep_fix(fix);
                }
            }
        }
        let _ = history::add(quest, shot);
        let is_racing = visit.race.is_some();
        let rival = self.save.rival_for(quest);
        let can_race = rival.is_some() || self.save.done.contains(&quest.id);
        let race = if can_race { history::race(quest, rival) } else { None };
        visit.race = race.filter(|race| is_racing || !race.is_over());
    }

    pub(super) fn challenge(&mut self, visit: &mut Visit, place: &str) -> Step {
        let quest = self.save.quest_at(self.world, place).filter(|_| !place.is_empty()).unwrap_or(visit.quest);
        let Some(run) = history::best_run(quest) else {
            say(2, "Win this quest first. Then your tries become a code for a friend.", gold);
            return Step::Wait;
        };
        let code = Challenge::new(quest, &run, self.save.crab_name()).code();
        view::challenge(quest, run.len(), &code);
        Step::Wait
    }

    pub(super) fn accept(&mut self, challenge: &Challenge) -> Step {
        let Some(quest) = challenge.quest_in(self.world) else {
            say(2, "This code is from a newer Rust Quest. Update the game first.", gold);
            return Step::Wait;
        };
        self.save.rival = challenge.text(quest);
        self.store();
        if self.save.done.contains(&quest.id) && !quest.is_staged() {
            self.start_fresh(quest)
        } else {
            Step::Leave(Flow::Go(quest))
        }
    }

    pub(super) fn again(&mut self, visit: &mut Visit, place: &str) -> Step {
        let quest = if place.is_empty() { Some(visit.quest) } else { self.save.quest_at(self.world, place) };
        let Some(quest) = quest.filter(|quest| self.save.done.contains(&quest.id)) else {
            say(
                2,
                "Win it once, then you can race against yourself. Try a quest that you know, like `again 1-3`.",
                gold,
            );
            return Step::Wait;
        };
        if quest.is_staged() {
            say(2, "This quest is one part of a bigger program, so it can't start again alone.", gold);
            return Step::Wait;
        }
        self.start_fresh(quest)
    }

    pub(super) fn beat(&mut self, code: &str, quest: &Quest) {
        let was_tame = self.save.is_tame(code);
        self.save.beaten.insert(format!("{code} {}", quest.id));
        if self.save.is_tame(code) && !was_tame {
            self.tell(Event::new(What::Tamed).with("monster", &self.world.monster(code).name));
        }
    }

    pub(super) fn show_tries(&mut self, visit: &mut Visit, _: &str) -> Step {
        let shots = history::shots(visit.quest);
        if shots.is_empty() {
            say(2, "There are no tries yet. Save your file first.", soft);
            return Step::Wait;
        }
        let show = view::tries(self.world, visit.quest, &shots);
        self.present(&show);
        Step::Wait
    }

    pub(super) fn go_back(&mut self, visit: &mut Visit, number: &str) -> Step {
        let shots = history::shots(visit.quest);
        let wanted = number.parse::<usize>().ok().and_then(|number| shots.get(number.checked_sub(1)?));
        let Some(shot) = wanted else {
            say(2, "Which try? Type `tries` to see all of them, then a number, like `back 2`.", gold);
            return Step::Wait;
        };
        match files::put(&shot.files) {
            Ok(()) => Step::Check,
            Err(problem) => {
                say(2, &format!("That did not work: {problem}"), gold);
                Step::Wait
            }
        }
    }
}
