use super::Game;
use super::commands::means;
use crate::check;
use crate::dice;
use crate::drill::{self, Answer, Gremlin, Question, Whose};
use crate::parallel::alongside;
use crate::player::{ECHO_XP, Event, SECOND_CHANCE_XP, What, today};
use crate::scene::Dungeon;
use crate::ui::*;
use crate::view::Encounter;
use crate::world::Quest;

const CALM: u32 = 2;
const RESTLESS: u32 = 6;
const NEWCOMER: usize = 4;
const WILD: &str = "⚔ SOMETHING COMES OUT OF THE BUSHES ⚔";

pub(super) type Ways = [Dungeon; 3];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Stranger {
    Gremlin,
    Apprentice,
    Anybody,
}

const ROAD: [Stranger; 4] = [Stranger::Anybody, Stranger::Gremlin, Stranger::Anybody, Stranger::Apprentice];

fn on_the_road(seed: u64) -> impl Iterator<Item = Stranger> {
    ROAD.into_iter().cycle().skip((seed % ROAD.len() as u64) as usize).take(ROAD.len())
}

pub(super) enum Leave {
    Skip,
    Quit,
}

impl Game {
    pub(super) fn meet(&mut self) -> Option<()> {
        self.calm += 1;
        let done = self.save.done.len();
        let seed = dice::hash(format!("meet {done}").as_bytes());
        let is_time = done >= NEWCOMER && (self.calm >= RESTLESS || self.calm >= CALM && seed.is_multiple_of(3));
        if !is_time {
            return Some(());
        }
        self.calm = 0;
        if let Some(id) = self.save.due_echoes(today()).first() {
            return self.echo(&id.clone(), WILD);
        }
        let question = on_the_road(seed >> 9).find_map(|stranger| match stranger {
            Stranger::Gremlin => self.trick.as_ref().and_then(Gremlin::question),
            Stranger::Apprentice => self.pupil(seed),
            Stranger::Anybody => drill::any(self.world, &self.save, Whose::Own, seed),
        });
        let Some(question) = question else { return Some(()) };
        self.trick = None;
        self.face(&question, WILD)
    }

    pub(super) fn set_a_trap(&mut self) {
        if self.trick.is_none() && self.save.done.len() >= NEWCOMER {
            let seed = dice::hash(format!("trap {}", self.save.done.len()).as_bytes());
            self.trick = Gremlin::start(self.world, &self.save, seed);
        }
    }

    fn pupil(&self, seed: u64) -> Option<Question> {
        let is_open = |quest: &&'static Quest| {
            self.save.quiz_right.contains(&quest.id) && !self.save.taught.contains_key(&quest.id)
        };
        let open: Vec<&'static Quest> = self.world.quests().filter(is_open).collect();
        open.get(seed as usize % open.len().max(1)).map(|quest| drill::teach(quest))
    }

    pub(super) fn echo(&mut self, id: &str, lead: &str) -> Option<()> {
        let (Some(quest), Some(echo)) = (self.world.quest(id), self.save.echoes.get(id).copied()) else {
            self.save.echoes.remove(id);
            return Some(());
        };
        let xp = if self.save.quiz_right.contains(id) { ECHO_XP } else { SECOND_CHANCE_XP };
        let question = Question::quiz(quest, "ECHO", xp);
        match self.ask(&question, lead) {
            Ok(answer) => {
                self.save.echoes.insert(id.to_string(), echo.answered(answer.is_right, today()));
                if answer.is_right {
                    self.save.echoes_right += 1;
                    self.save.quiz_right.insert(id.to_string());
                }
                self.store();
            }
            Err(Leave::Skip) => return Some(()),
            Err(Leave::Quit) => return None,
        }
        self.pause()
    }

    pub(super) fn face(&mut self, question: &Question, lead: &str) -> Option<()> {
        match self.ask(question, lead) {
            Ok(_) => self.pause(),
            Err(Leave::Skip) => Some(()),
            Err(Leave::Quit) => None,
        }
    }

    pub(super) fn ask(&mut self, question: &Question, lead: &str) -> Result<Answer, Leave> {
        self.ask_in(question, lead, None)
    }

    pub(super) fn ask_in(&mut self, question: &Question, lead: &str, ways: Option<&Ways>) -> Result<Answer, Leave> {
        let dungeon = |way: usize| ways.map(|ways| ways[way].clone());
        *self.save.beasts.entry(question.who.clone()).or_default() += 1;
        let from = self.save.xp;
        self.present(&Encounter { dungeon: dungeon(0), ..self.encounter(question, None, from, lead) }.page());
        let answer = self.answer(question)?;
        if answer.is_right {
            self.save.xp += question.xp;
            self.beat(&question.who, question.quest);
        }
        self.store();
        let dungeon = dungeon(if answer.is_right { 1 } else { 2 });
        self.present(&Encounter { dungeon, ..self.encounter(question, Some(&answer), from, lead) }.page());
        if answer.is_right {
            self.keep_streak().iter().for_each(|text| say(2, text, gold));
        }
        self.pay_awards();
        Ok(answer)
    }

    fn encounter<'a>(
        &'a self,
        question: &'a Question,
        answer: Option<&'a Answer>,
        from: u32,
        lead: &'a str,
    ) -> Encounter<'a> {
        let (world, save, voice) = (self.world, &self.save, self.voice.as_str());
        Encounter { world, save, lead, question, answer, from, voice, dungeon: None }
    }

    pub(super) fn answer(&mut self, question: &Question) -> Result<Answer, Leave> {
        rule();
        loop {
            put!("  Your answer: ");
            flush();
            let line = self.input.line().ok_or(Leave::Quit)?;
            if means(&line, "skip") {
                return Err(Leave::Skip);
            }
            if means(&line, "q") {
                return Err(Leave::Quit);
            }
            if let Some(answer) = question.judge(&line) {
                return Ok(self.proved(question, answer));
            }
            out!("  {}", soft(question.how()));
        }
    }

    fn proved(&mut self, question: &Question, mut answer: Answer) -> Answer {
        if let Some((proof, code)) = question.proof(&answer) {
            out!("  {}", soft("⚙ I try it out..."));
            flush();
            let report = alongside(|| check::trial(proof.quest, &code), |busy| _ = play_while(&Blank, None, busy));
            answer.is_right = report.distance() < proof.bound;
            answer.note = report.errors().first().map(|note| note.title()).unwrap_or_default();
        }
        self.sing(if answer.is_right { "right" } else { "wrong" });
        self.tell(Event::new(if answer.is_right { What::Right } else { What::Wrong }));
        answer
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn every_stranger_is_the_first_one_sometimes() {
        let first: BTreeSet<Stranger> = (0..4).filter_map(|seed| on_the_road(seed).next()).collect();
        assert_eq!(first.len(), 3);
        let all: BTreeSet<Stranger> = on_the_road(3).collect();
        assert_eq!(all, first);
    }
}
