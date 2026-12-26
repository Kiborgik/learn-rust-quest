use super::Game;
use super::commands::means;
use crate::player::{Echo, QUIZ_XP, today};
use crate::ui::{say, soft};
use crate::view;
use crate::world::Quest;

const OLD_QUESTS: &str = "ECHOES FROM OLD QUESTS";

impl Game {
    pub(super) fn keep_quiz(&mut self, quest: &Quest, is_right: bool) {
        self.save.quiz_done.insert(quest.id.clone());
        if is_right {
            self.save.quiz_right.insert(quest.id.clone());
            self.save.xp += self.worth(QUIZ_XP);
        }
        self.save.echoes.insert(quest.id.clone(), Echo::first(is_right, today()));
        self.store();
    }

    pub(super) fn echoes(&mut self) -> Option<()> {
        let due = self.save.due_echoes(today());
        if due.is_empty() {
            say(2, "There are no old questions today.", soft);
            return Some(());
        }
        view::echoes_waiting(due.len());
        if means(&self.input.line()?, "skip") {
            return Some(());
        }
        due.iter().try_for_each(|id| self.echo(id, OLD_QUESTS))
    }
}
