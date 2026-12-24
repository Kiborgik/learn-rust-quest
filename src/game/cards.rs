use super::Game;
use super::commands::{self, Action};
use crate::dice;
use crate::player::{ECHO_XP, Echo, QUIZ_XP, SECOND_CHANCE_XP, today};
use crate::ui::*;
use crate::view;
use crate::world::Quest;

const LETTERS: [&str; 6] = ["a", "b", "c", "d", "e", "f"];

impl Game {
    pub(super) fn quiz(&mut self, quest: &Quest) -> Option<()> {
        let id = &quest.id;
        if self.save.quiz_done.contains(id) {
            return Some(());
        }
        let right = self.ask(quest, "🧠 QUIZ", QUIZ_XP)?;
        self.save.quiz_done.insert(id.clone());
        if right {
            self.save.quiz_right.insert(id.clone());
        }
        self.save.echoes.insert(id.clone(), Echo::first(right, today()));
        self.store();
        Some(())
    }

    pub(super) fn echoes(&mut self) -> Option<()> {
        let due = self.save.due_echoes(today());
        if due.is_empty() {
            say(2, "There are no old questions today.", dim);
            return Some(());
        }
        view::echoes_waiting(due.len());
        if commands::parse(&self.input.line()?).is_some_and(|(action, _)| action == Action::Skip) {
            return Some(());
        }
        for id in due {
            let (Some(quest), Some(echo)) = (self.world.quest(&id), self.save.echoes.get(&id).copied()) else {
                self.save.echoes.remove(&id);
                continue;
            };
            let missed_before = !self.save.quiz_right.contains(&id);
            let right = self.ask(quest, "🔁 ECHO", if missed_before { SECOND_CHANCE_XP } else { ECHO_XP })?;
            self.save.echoes.insert(id.clone(), echo.answered(right, today()));
            if right {
                self.save.quiz_right.insert(id);
                self.save.echoes_right += 1;
                self.keep_streak();
            }
            self.pay_awards();
        }
        Some(())
    }

    fn ask(&mut self, quest: &Quest, kind: &str, xp: u32) -> Option<bool> {
        let quiz = &quest.brief.quiz;
        println!();
        rule();
        println!("  {}  {}\n", bold(cyan(kind)), dim(format!("+{xp} XP · {} {}", quest.code, quest.brief.title)));
        print_blocks(&quiz.question, 2);
        println!();
        let order = dice::shuffled(dice::hash(quest.id.as_bytes()), quiz.options.len());
        for (letter, &option) in LETTERS.iter().zip(&order) {
            say_after(2, &format!("{letter}) "), bold, &quiz.options[option], as_is);
        }
        let right = order.iter().position(|&option| option == quiz.answer)?;
        let correct = self.letter(order.len())? == right;
        println!();
        if correct {
            self.save.xp += xp;
            println!("  {} {}", bold(green("✔ Right!")), yellow(format!("+{xp} XP")));
        } else {
            println!(
                "  {} The right answer is {}). You will see this question again.",
                bold(red("✘ No.")),
                LETTERS[right]
            );
        }
        print_blocks(&quiz.explain, 2);
        rule();
        Some(correct)
    }

    fn letter(&self, count: usize) -> Option<usize> {
        loop {
            print!("\n  Your answer: ");
            flush();
            let line = self.input.line()?.trim().to_lowercase();
            if let Some(index) = LETTERS[..count].iter().position(|l| *l == line) {
                return Some(index);
            }
            print!("  {}", dim(format!("Type a letter from a to {}.", LETTERS[count - 1])));
        }
    }
}
