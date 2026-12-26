mod cards;
mod commands;
mod dungeon;
mod editor;
mod input;
mod meet;
pub mod own;
mod pages;
mod past;
mod play;
mod prepare;
mod replay;
pub mod reset;
mod story;
#[cfg(test)]
mod tests;
mod visit;
mod win;

pub use input::Input;

use crate::drill::Gremlin;
use crate::player::{Event, Save, What, today};
use crate::ui;
use crate::view;
use crate::world::{Quest, World};
use std::collections::BTreeSet;
use std::time::Instant;

pub struct Game {
    world: &'static World,
    save: Save,
    started: Save,
    input: Input,
    combo: u32,
    heat: u32,
    first_run: bool,
    moved: bool,
    disasters: BTreeSet<&'static str>,
    voice: String,
    awake: Instant,
    calm: u32,
    trick: Option<Gremlin>,
    is_guest: bool,
}

enum Flow {
    Next,
    Skip,
    Go(&'static Quest),
    Quit,
}

impl Game {
    pub fn new(world: &'static World, input: Input) -> Game {
        let mut save = Save::load();
        let moved = save.heal(world);
        save.adopt_quizzes(today());
        ui::wear(&save.skin);
        let first_run = !Save::exists();
        Game {
            world,
            started: save.clone(),
            save,
            input,
            combo: 0,
            heat: 0,
            first_run,
            moved,
            disasters: BTreeSet::new(),
            voice: String::new(),
            awake: Instant::now(),
            calm: 0,
            trick: None,
            is_guest: false,
        }
    }

    pub fn run(&mut self, start: Option<&'static Quest>, improved: &[&Quest]) {
        if self.greet(improved).is_some() {
            self.wander(start);
        }
        self.store();
        let quests = self.save.done.len().saturating_sub(self.started.done.len());
        view::goodbye(self.world, &self.save, quests, self.save.xp.saturating_sub(self.started.xp));
    }

    fn greet(&mut self, improved: &[&Quest]) -> Option<()> {
        ui::clear();
        if self.first_run {
            self.present(&view::welcome(self.world));
            view::press_enter("to start");
            self.input.enter()?;
            if self.greet_the_season() {
                self.pause()?;
            }
            self.tell(Event::new(What::Start));
            return Some(());
        }
        if self.moved {
            view::better_order();
        }
        if !improved.is_empty() {
            view::improved_quests(improved);
        }
        let is_special = self.greet_the_season();
        if self.moved || !improved.is_empty() || is_special {
            view::press_enter("to go on");
            self.input.enter()?;
        }
        self.pay_awards();
        if self.save.due_echoes(today()).is_empty() { Some(()) } else { self.echoes() }
    }

    fn wander(&mut self, start: Option<&'static Quest>) {
        let mut next = start.or_else(|| self.save.upcoming(self.world, 0));
        loop {
            if next.is_none() {
                view::the_end(self.world, &self.save);
                if self.pause().is_none() {
                    return;
                }
            }
            let here = || self.world.quest(&self.save.at).or(self.world.quests().last());
            let Some(quest) = next.or_else(here) else { return };
            next = match self.play(quest) {
                Flow::Next if self.meet().is_none() => return,
                Flow::Next => self.save.upcoming(self.world, 0),
                Flow::Skip => self.save.upcoming(self.world, 1),
                Flow::Go(place) => Some(place),
                Flow::Quit => return,
            };
        }
    }

    fn start_over(&mut self, save: Save) {
        self.started = save.clone();
        self.save = save;
        self.combo = 0;
    }

    fn worth(&self, xp: u32) -> u32 {
        if self.is_guest { 0 } else { xp }
    }

    fn store(&self) {
        if self.is_guest {
            return;
        }
        if let Err(problem) = self.save.store() {
            ui::say(2, &format!("Your progress could not be saved: {problem}"), ui::bad);
        }
    }
}
