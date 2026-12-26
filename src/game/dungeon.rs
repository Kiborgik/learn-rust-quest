use super::commands::Step;
use super::meet::{Leave, Ways};
use super::visit::Visit;
use super::{Flow, Game};
use crate::dice;
use crate::drill::{self, Question, Whose};
use crate::player::{Chest, Event, Gift, What, today};
use crate::scene::{Door, Dungeon};
use crate::ui::{Size, gold, say, soft};
use crate::view;

const ROOMS: usize = 5;
const HEARTS: usize = 3;
const HEART_XP: u32 = 10;
const LEAD: &str = "THE DAILY DUNGEON";
const NEWCOMER: usize = 4;

impl Game {
    pub(super) fn dungeon(&mut self, _: &mut Visit, _: &str) -> Step {
        if self.save.done.len() < NEWCOMER {
            say(2, &format!("The door is still closed. It opens when you have won {NEWCOMER} quests."), soft);
            return Step::Wait;
        }
        if self.save.dungeon_day == today() {
            say(2, "You were in the dungeon today. Tomorrow its rooms are new.", soft);
            return Step::Wait;
        }
        self.save.dungeon_day = today();
        self.store();
        match self.explore() {
            Some(()) => Step::Wait,
            None => Step::Leave(Flow::Quit),
        }
    }

    fn explore(&mut self) -> Option<()> {
        let seed = |room: usize| dice::hash(format!("dungeon {} {room}", today()).as_bytes());
        let questions: Vec<Question> =
            (0..ROOMS).filter_map(|room| drill::any(self.world, &self.save, Whose::Ours, seed(room))).collect();
        let mut doors = vec![Door::Closed; questions.len()];
        let mut hearts = HEARTS;
        for (here, question) in questions.iter().enumerate() {
            let mini = |question: &Question| self.world.monster(&question.who).face.mini();
            let way = |door: Door| {
                let mut rooms: Vec<(Door, String)> = doors.iter().copied().zip(questions.iter().map(mini)).collect();
                rooms[here].0 = door;
                let hearts = hearts - usize::from(door == Door::Lost);
                Dungeon { rooms, here, walks: door == Door::Open, hearts, most_hearts: HEARTS, size: Size::Big }
            };
            let ways: Ways = [Door::Open, Door::Won, Door::Lost].map(way);
            let is_right = match self.ask_in(question, LEAD, Some(&ways)) {
                Ok(answer) => answer.is_right,
                Err(Leave::Skip) => false,
                Err(Leave::Quit) => return None,
            };
            doors[here] = if is_right { Door::Won } else { Door::Lost };
            hearts -= usize::from(!is_right);
            self.pause()?;
            if hearts == 0 {
                say(
                    2,
                    "Your last heart is gone, and the dungeon puts you back on the street. Come back tomorrow.",
                    gold,
                );
                return Some(());
            }
        }
        self.open_the_treasure(hearts as u32)
    }

    fn open_the_treasure(&mut self, hearts: u32) -> Option<()> {
        let gift = Gift::Xp(hearts * HEART_XP);
        self.save.xp += hearts * HEART_XP;
        self.tell(Event::new(What::Found).with("thing", gift.name()));
        self.store();
        self.present(&view::chest(self.world, &Chest { gift, fact: None }));
        say(2, "You found the treasure at the end of the dungeon. Every heart that you kept gives XP.", gold);
        self.pay_awards();
        Some(())
    }
}
