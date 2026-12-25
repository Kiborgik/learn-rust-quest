mod cards;
mod commands;
mod input;
mod play;
pub mod reset;
#[cfg(test)]
mod tests;
mod visit;
mod win;

pub use input::Input;

use crate::player::{Save, today};
use crate::ui;
use crate::view;
use crate::world::{Quest, World};

pub struct Game {
    world: &'static World,
    save: Save,
    started: Save,
    input: Input,
    combo: u32,
    first_run: bool,
    moved: bool,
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
        Game { world, started: save.clone(), save, input, combo: 0, first_run: !Save::exists(), moved }
    }

    pub fn run(&mut self, start: Option<&'static Quest>, improved: &[&Quest]) {
        if self.greet(improved).is_some() {
            self.wander(start);
        }
        self.store();
        let quests = self.save.done.len().saturating_sub(self.started.done.len());
        view::goodbye(quests, self.save.xp.saturating_sub(self.started.xp), &self.save);
    }

    fn greet(&mut self, improved: &[&Quest]) -> Option<()> {
        ui::clear();
        if self.first_run {
            view::welcome();
            commands::print_commands();
            view::tips();
            view::press_enter("to start");
            self.input.line()?;
            return Some(());
        }
        if self.moved {
            view::better_order();
        }
        if !improved.is_empty() {
            view::improved_quests(improved);
        }
        if self.moved || !improved.is_empty() {
            view::press_enter("to go on");
            self.input.line()?;
        }
        self.pay_awards();
        if self.save.due_echoes(today()).is_empty() { Some(()) } else { self.echoes() }
    }

    fn wander(&mut self, start: Option<&'static Quest>) {
        let mut next = start.or_else(|| self.save.upcoming(self.world, 0));
        while let Some(quest) = next {
            next = match self.play(quest) {
                Flow::Next => self.save.upcoming(self.world, 0),
                Flow::Skip => self.save.upcoming(self.world, 1),
                Flow::Go(place) => Some(place),
                Flow::Quit => return,
            };
        }
        self.fresh_page();
        view::the_end();
        view::map(self.world, &self.save, None);
        view::what_next();
    }

    fn fresh_page(&self) {
        ui::clear();
        view::header(self.world, &self.save);
    }

    fn start_over(&mut self, save: Save) {
        self.started = save.clone();
        self.save = save;
        self.combo = 0;
    }

    fn store(&self) {
        if let Err(problem) = self.save.store() {
            ui::say(2, &format!("Your progress could not be saved: {problem}"), ui::red);
        }
    }
}
