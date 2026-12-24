use super::commands::{self, Action};
use super::visit::Visit;
use super::{Flow, Game};
use crate::player::{self, FIRST_TRY_XP, awards, earned, rank_index, today};
use crate::ui::*;
use crate::view;
use crate::world::Quest;

impl Game {
    pub(super) fn win(&mut self, visit: &Visit) -> Flow {
        let quest = visit.quest;
        if self.save.done.contains(&quest.id) {
            let clean = visit.started_broken && !visit.helped && self.save.hinted.remove(&quest.id);
            view::won_again(clean);
            if clean {
                self.pay_awards();
            }
            return self.move_on(quest);
        }
        let rank = rank_index(self.save.xp);
        let hinted = self.save.hinted.contains(&quest.id);
        let first_try = !hinted && self.save.tries.get(&quest.id) == Some(&1);
        view::win(quest, visit.hp.as_ref(), self.save.done.len());
        count_up("  ", quest.xp);
        println!();

        let mut bonuses = Vec::new();
        if first_try {
            self.save.first_try.insert(quest.id.clone());
            bonuses.push(("🎯 first try".to_string(), FIRST_TRY_XP));
        }
        if !hinted {
            self.combo += 1;
            bonuses.push((format!("⚡ {} wins without a hint", self.combo), player::combo_xp(self.combo)));
        }
        self.keep_streak();
        if self.save.claim_daily_bonus(today()) {
            bonuses.push(("☀ first win of the day".to_string(), player::daily_xp(self.save.streak)));
        }
        bonuses.retain(|(_, xp)| *xp > 0);
        view::bonuses(&bonuses);
        self.save.xp += quest.xp + bonuses.iter().map(|(_, xp)| xp).sum::<u32>();
        self.save.done.insert(quest.id.clone());
        self.store();

        if let Some(report) = &visit.last {
            view::result(report);
        }
        view::victory_words(quest);
        if self.quiz(quest).is_none() {
            return Flow::Quit;
        }
        if quest.boss && self.save.earn_torch() {
            view::torch();
        }
        self.pay_awards();
        if rank_index(self.save.xp) > rank {
            view::rank_up(rank_index(self.save.xp));
        }
        if quest.boss {
            view::region_cleared(self.world, &self.save, self.world.region_of(quest));
        }
        self.move_on(quest)
    }

    fn move_on(&self, quest: &Quest) -> Flow {
        loop {
            view::press_enter("for the next quest, s to see our solution, or q to quit");
            let Some(line) = self.input.line() else { return Flow::Quit };
            match commands::parse(&line) {
                Some((Action::Quit, _)) => return Flow::Quit,
                Some((Action::Solution, _)) => view::solution(quest),
                _ => return Flow::Next,
            }
        }
    }

    pub(super) fn keep_streak(&mut self) {
        let day = self.save.win_on(today());
        view::streak(&day, &self.save);
    }

    pub(super) fn pay_awards(&mut self) {
        for award in awards(self.world) {
            if !self.save.awards.contains(&award.id) && earned(self.world, &self.save, award.rule) {
                self.save.xp += award.xp;
                view::award(&award);
                self.save.awards.insert(award.id);
            }
        }
        self.store();
    }
}
