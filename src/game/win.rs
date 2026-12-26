use super::commands::Step;
use super::input::Heard;
use super::meet::Leave;
use super::visit::Visit;
use super::{Flow, Game};
use crate::check::{self, Polish, Seal};
use crate::drill::Question;
use crate::history;
use crate::player::*;
use crate::ui::set_fever;
use crate::view;
use crate::world::Quest;
use std::time::Duration;

const PATIENCE: Duration = Duration::from_millis(if cfg!(test) { 0 } else { 1200 });
const PULSE: Duration = Duration::from_millis(200);
const LONG: u32 = 5;

impl Game {
    pub(super) fn win(&mut self, visit: &mut Visit) -> Flow {
        let polish = Polish::start(self.world, visit.quest);
        let is_new = !self.save.done.contains(&visit.quest.id);
        let won = if is_new { self.celebrate(visit, &polish) } else { self.win_again(visit, &polish) };
        self.set_a_trap();
        if won.is_none() { Flow::Quit } else { self.move_on(visit, &polish) }
    }

    fn win_again(&mut self, visit: &Visit, polish: &Polish) -> Option<()> {
        let quest = visit.quest;
        let is_clean = visit.started_broken && !visit.helped && self.save.hinted.remove(&quest.id);
        self.tell(Event::new(What::Again));
        self.save.rival.clear();
        let from = self.save.xp;
        let mut news = vec![if is_clean { view::NOW_CLEAN } else { view::NO_NEW_XP }.to_string()];
        let mut bonuses = Vec::new();
        if let Some(race) = visit.race.as_ref().filter(|race| !race.own.is_empty()) {
            news = vec![view::result_of(race)];
            bonuses.extend(race.is_record.then(|| ("new record".to_string(), DRILL_XP)));
        }
        if history::is_from_scratch(quest) && self.save.plus.insert(quest.id.clone()) {
            news.push("You wrote it from an empty file. Type `plus` for the next one.".into());
            bonuses.push(("from nothing".to_string(), quest.xp / 2));
        }
        self.save.xp += bonuses.iter().map(|(_, xp)| xp).sum::<u32>();
        let mut prize = view::Prize { from, is_again: true, news, bonuses, ..view::Prize::default() };
        self.judge_style(quest, polish, &mut prize);
        prize.awards = self.earn_awards();
        prize.to = self.save.xp;
        let win = self.win_page(visit, &prize)?;
        self.present(&win);
        Some(())
    }

    fn judge_style(&mut self, quest: &Quest, polish: &Polish, prize: &mut view::Prize) {
        prize.golden = check::golden(self.world, quest).map(|golden| {
            let xp =
                if golden.is_reached && self.save.golden.insert(quest.id.clone()) { self.worth(GOLDEN_XP) } else { 0 };
            self.save.xp += xp;
            (golden, xp)
        });
        prize.seals = self.keep_seals(quest, polish.seals(PATIENCE));
    }

    fn keep_seals(&mut self, quest: &Quest, seals: Vec<Seal>) -> Vec<(Seal, u32)> {
        let worth = self.worth(SEAL_XP);
        let keep = |seal: Seal| {
            let is_new = seal.tip.is_none() && self.save.seals.insert(format!("{} {}", seal.tool, quest.id));
            let xp = if is_new { worth } else { 0 };
            self.save.xp += xp;
            (seal, xp)
        };
        seals.into_iter().map(keep).collect()
    }

    fn celebrate(&mut self, visit: &Visit, polish: &Polish) -> Option<()> {
        let quest = visit.quest;
        let from = self.save.xp;
        let bonuses = self.bonuses(quest);
        self.tell_the_win(quest);
        self.save.rival.clear();
        let mut news: Vec<String> = self.keep_streak().into_iter().collect();
        news.extend(self.is_guest.then(|| view::OWN_QUEST.to_string()));
        news.extend(visit.race.as_ref().map(view::result_of));
        self.save.xp += self.worth(quest.xp) + bonuses.iter().map(|(_, xp)| xp).sum::<u32>();
        self.save.done.insert(quest.id.clone());
        let chest = if quest.boss || self.is_guest { None } else { self.save.open_chest(self.world, quest) };
        self.store();

        let foe = visit.before.as_ref().and_then(|(report, _)| report.monster(self.world));
        let is_new = !self.save.quiz_done.contains(&quest.id);
        let quiz = || Question::quiz(quest, "QUIZ", self.worth(QUIZ_XP));
        let question = is_new.then(|| Question { comes_back: !self.is_guest, ..quiz() });
        let foe = foe.map(|code| self.world.monster(code));
        let mut prize = view::Prize { from, to: self.save.xp, foe, bonuses, news, question, ..view::Prize::default() };
        let win = self.win_page(visit, &prize)?;
        self.present(&win);
        if let Some(question) = &prize.question {
            match self.answer(question) {
                Ok(answer) => {
                    self.keep_quiz(quest, answer.is_right);
                    prize.answer = Some(answer);
                }
                Err(Leave::Skip) => prize.question = None,
                Err(Leave::Quit) => return None,
            }
        }
        if quest.boss && self.save.earn_torch() {
            prize.news.push(view::TORCH.to_string());
        }
        self.judge_style(quest, polish, &mut prize);
        prize.awards = self.earn_awards();
        (prize.to, prize.is_over) = (self.save.xp, true);
        self.win_page(visit, &prize)?;
        if let Some(chest) = chest {
            self.pause()?;
            self.tell(Event::new(What::Found).with("thing", chest.gift.name()));
            self.present(&view::chest(self.world, &chest));
        }
        if rank_index(self.save.xp) > rank_index(from) {
            self.pause()?;
            self.tell(Event::new(What::Ranked).with("rank", RANKS[rank_index(self.save.xp)].name));
            self.present(&view::rank_up(self.world, &self.save, from));
        }
        let region = self.world.region_of(quest);
        if !self.is_guest && self.save.has_cleared(region) {
            self.pause()?;
            self.tell(Event::new(What::Cleared).with("region", &region.name));
            self.present(&view::region_cleared(self.world, &self.save, region));
            self.pause()?;
            view::code(self.world, &self.save, region).iter().for_each(|show| self.present(show));
        }
        let act = self.world.act_of(region);
        if !self.is_guest && act.regions.iter().all(|region| self.save.has_cleared(region)) {
            self.pause()?;
            view::parade(self.world, &self.save, Some(act)).iter().for_each(|show| self.present(show));
        }
        Some(())
    }

    fn tell_the_win(&mut self, quest: &Quest) {
        let tries = self.save.tries.get(&quest.id).copied().unwrap_or(1);
        let what = if quest.boss {
            What::Boss
        } else if tries >= LONG {
            What::Long
        } else {
            What::Won
        };
        *self.save.days.entry(today().to_string()).or_default() += 1;
        self.tell(Event::new(what).with("quest", &quest.brief.title).with("tries", tries));
    }

    fn win_page(&self, visit: &Visit, prize: &view::Prize) -> Option<view::Show> {
        let (world, save, voice) = (self.world, &self.save, self.voice.as_str());
        let win = view::Win { world, save, voice, quest: visit.quest, report: visit.report()?, prize };
        Some(win.page())
    }

    fn move_on(&mut self, visit: &mut Visit, polish: &Polish) -> Flow {
        let quest = visit.quest;
        let ask = || view::press_enter("for the next quest, s to see our solution, or q to quit");
        ask();
        loop {
            match self.input.within(PULSE) {
                Heard::Line(line) => match self.obey(visit, &line) {
                    Step::Check => return Flow::Next,
                    Step::Leave(flow) => return flow,
                    Step::Wait => ask(),
                },
                Heard::Closed => return Flow::Quit,
                Heard::Nothing => {
                    let seals = self.keep_seals(quest, polish.seals(Duration::ZERO));
                    if !seals.is_empty() {
                        self.store();
                        view::style(&seals, None, &quest.brief.settings.golden);
                        ask();
                    }
                }
            }
        }
    }

    fn bonuses(&mut self, quest: &Quest) -> Vec<(String, u32)> {
        let mut bonuses = Vec::new();
        if self.is_guest {
            return bonuses;
        }
        let is_hinted = self.save.hinted.contains(&quest.id);
        if !is_hinted && self.save.tries.get(&quest.id) == Some(&1) {
            self.save.first_try.insert(quest.id.clone());
            bonuses.push(("first try".to_string(), FIRST_TRY_XP));
        }
        if !is_hinted {
            self.combo += 1;
            bonuses.push((format!("{} wins without a hint", self.combo), combo_xp(self.combo)));
        }
        if std::mem::take(&mut self.save.rested) > 0 {
            bonuses.push(("rested".to_string(), quest.xp / 2));
        }
        if self.heat > view::FEVER {
            bonuses.push(("fever".to_string(), quest.xp));
        }
        self.heat = 0;
        set_fever(false);
        if self.save.claim_daily_bonus(today()) {
            bonuses.push(("first win of the day".to_string(), daily_xp(self.save.streak.max(1))));
        }
        bonuses.extend(self.oath_bonus(quest));
        bonuses.retain(|(_, xp)| *xp > 0);
        bonuses
    }

    pub(super) fn keep_streak(&mut self) -> Option<String> {
        if self.is_guest {
            return None;
        }
        let day = self.save.win_on(today());
        view::streak(&day, &self.save)
    }

    pub(super) fn earn_awards(&mut self) -> Vec<Award> {
        let is_new = |game: &Game, award: &Award| {
            !game.save.awards.contains(&award.id) && earned(game.world, &game.save, award.rule)
        };
        let mut won = Vec::new();
        for award in awards(self.world) {
            if is_new(self, &award) {
                self.save.xp += self.worth(award.xp);
                self.save.awards.insert(award.id.clone());
                won.push(award);
            }
        }
        self.store();
        won
    }

    pub(super) fn pay_awards(&mut self) {
        self.earn_awards().iter().for_each(view::award);
    }
}
