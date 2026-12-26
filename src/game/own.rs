use super::commands::Step;
use super::visit::Visit;
use super::{Flow, Game};
use crate::files;
use crate::maker::{self, file_name};
use crate::player::{Save, awards};
use crate::ui::{bad, gold, say, set_fever};
use crate::view;
use crate::world::{World, own_world};
use std::mem::replace;

fn load() -> Result<&'static World, String> {
    own_world(&files::home()).map(|world| &*Box::leak(Box::new(world)))
}

pub fn make(name: &str) {
    let name = file_name(name);
    match (name.is_empty(), load()) {
        (false, _) => view::made(&name, maker::make(&name)),
        (true, Ok(world)) => view::own_quests(world),
        (true, Err(problem)) => say(2, &format!("One of your quests has a problem. {problem}"), bad),
    }
}

impl Game {
    pub(super) fn make(&mut self, _: &mut Visit, name: &str) -> Step {
        make(name);
        Step::Wait
    }

    pub(super) fn play_own(&mut self, visit: &mut Visit, name: &str) -> Step {
        match self.play_as_guest(name) {
            Some(true) => Step::Leave(Flow::Go(visit.quest)),
            Some(false) => Step::Wait,
            None => Step::Leave(Flow::Quit),
        }
    }

    pub fn play_as_guest(&mut self, name: &str) -> Option<bool> {
        let own = load().and_then(|own| {
            let quest =
                maker::find(own, &file_name(name)).ok_or("There is no such quest. `make` shows yours.".to_string())?;
            files::restore(own, quest).map_err(|problem| problem.to_string())?;
            Ok((own, quest))
        });
        let (own, quest) = match own {
            Ok(found) => found,
            Err(problem) => {
                say(2, &problem, gold);
                return Some(false);
            }
        };
        let guest = Save {
            awards: awards(own).into_iter().map(|award| award.id).collect(),
            done: Default::default(),
            ..self.save.clone()
        };
        let home = (
            replace(&mut self.world, own),
            replace(&mut self.save, guest),
            replace(&mut self.is_guest, true),
            replace(&mut self.combo, 0),
            replace(&mut self.heat, 0),
            self.trick.take(),
        );
        set_fever(false);
        let mut next = Some(quest);
        let mut goes_on = true;
        while let Some(quest) = next {
            next = match self.play(quest) {
                Flow::Go(quest) => Some(quest),
                flow => {
                    goes_on = !matches!(flow, Flow::Quit);
                    None
                }
            };
        }
        (self.world, self.save, self.is_guest, self.combo, self.heat, self.trick) = home;
        set_fever(self.heat >= view::FEVER);
        goes_on.then_some(true)
    }
}
