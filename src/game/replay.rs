use super::commands::Step;
use super::visit::Visit;
use super::{Flow, Game};
use crate::dice;
use crate::drill::{self, Whose};
use crate::files;
use crate::player::today;
use crate::ui::{bad, gold, say, soft};
use crate::world::{Block, Quest};

const FIVE: &str = "FIVE MINUTES";
const SMALL: usize = 4;

fn is_small(quest: &Quest) -> bool {
    let new_lines = |block: &Block| match block {
        Block::Code { body, .. } => body.lines().filter(|line| line.starts_with('+')).count(),
        _ => 0,
    };
    !quest.boss && !quest.is_staged() && quest.brief.solution.iter().map(new_lines).sum::<usize>() <= SMALL
}

impl Game {
    pub(super) fn plus(&mut self, visit: &mut Visit, place: &str) -> Step {
        let there = self.save.quest_at(self.world, place).unwrap_or(visit.quest);
        let region = self.world.region_of(there);
        if !self.save.has_cleared(region) {
            say(
                2,
                "New Game Plus opens when you have won every quest of a region. Then you start with empty files.",
                soft,
            );
            return Step::Wait;
        }
        let is_open = |quest: &&'static Quest| !quest.is_staged() && !self.save.plus.contains(&quest.id);
        let Some(quest) = region.quests.iter().find(is_open) else {
            say(2, &format!("You wrote all of **{}** from empty files. Nothing is left here.", region.name), gold);
            return Step::Wait;
        };
        match files::empty(self.world, quest) {
            Ok(()) => Step::Leave(Flow::Go(quest)),
            Err(problem) => {
                say(2, &format!("That did not work: {problem}"), bad);
                Step::Wait
            }
        }
    }

    pub(super) fn five(&mut self, _: &mut Visit, _: &str) -> Step {
        let due = self.save.due_echoes(today()).into_iter().next();
        let seed = dice::hash(format!("five {} {}", today(), self.save.xp).as_bytes());
        let answered = match (due, drill::any(self.world, &self.save, Whose::Own, seed)) {
            (Some(id), _) => self.echo(&id, FIVE),
            (None, Some(question)) => self.face(&question, FIVE),
            (None, None) => Some(()),
        };
        if answered.is_none() {
            return Step::Leave(Flow::Quit);
        }
        let next = self.save.upcoming(self.world, 0);
        let light = |quest: &&'static Quest| self.save.light(&quest.id, today()).map(|light| (light * 100.0) as u32);
        let old = self.world.quests().filter(|quest| is_small(quest) && light(quest).is_some()).min_by_key(light);
        match (next.filter(|quest| is_small(quest)), old) {
            (Some(quest), _) => Step::Leave(Flow::Go(quest)),
            (None, Some(quest)) => self.start_fresh(quest),
            (None, None) => next.map_or(Step::Wait, |quest| Step::Leave(Flow::Go(quest))),
        }
    }
}
