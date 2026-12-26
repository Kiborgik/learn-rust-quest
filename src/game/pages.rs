use super::Game;
use super::commands::{Step, print_commands};
use super::visit::Visit;
use crate::files;
use crate::player::{Event, What};
use crate::ui::{self, Shot, file_link, gold, link, may_break, page, play, play_while, say, soft, spread};
use crate::view;
use crate::world::{Beast, Region};
use std::time::{Duration, Instant};

const REST: Duration = Duration::from_mins(3);
const LONGEST_NAME: usize = 16;

impl Game {
    pub(super) fn show_lesson(&mut self, visit: &mut Visit, _: &str) -> Step {
        self.facts(visit).lesson();
        Step::Wait
    }

    pub(super) fn show_why(&mut self, visit: &mut Visit, _: &str) -> Step {
        if let Some(show) = visit.report().and_then(|report| view::explain(self.world, report)) {
            self.present(&show);
            self.tell(Event::new(What::Read));
        }
        Step::Wait
    }

    pub(super) fn show_solution(&mut self, visit: &mut Visit, _: &str) -> Step {
        if self.may_look(visit).is_some() {
            visit.helped = true;
            view::solution(self.world, &self.save, visit.quest);
        } else {
            say(2, "You can see it after the last hint, or after you win.", soft);
        }
        Step::Wait
    }

    pub(super) fn show_map(&mut self, visit: &mut Visit, place: &str) -> Step {
        let there = self.save.quest_at(self.world, place).unwrap_or(visit.quest);
        let region = self.world.region_of(there);
        if let Some(stage) = view::map(self.world, &self.save, region) {
            let lands = view::lands(self.world, &self.save, region, stage.room);
            play(&lands, Some(stage), &|| self.input.is_waiting() || visit.has_changes());
        }
        Step::Wait
    }

    pub(super) fn show_trophies(&mut self, _: &mut Visit, _: &str) -> Step {
        view::trophies(self.world, &self.save);
        Step::Wait
    }

    pub(super) fn show_beasts(&mut self, _: &mut Visit, wanted: &str) -> Step {
        let wanted = wanted.to_lowercase();
        let is_it = |beast: &&Beast| {
            let is_met = self.save.beasts.contains_key(&beast.code);
            is_met && (beast.code.to_lowercase() == wanted || beast.name.to_lowercase().contains(&wanted))
        };
        match self.world.beasts.iter().find(is_it).filter(|_| !wanted.is_empty()) {
            Some(beast) => view::beast(self.world, &self.save, beast),
            None => view::bestiary(self.world, &self.save),
        }
        Step::Wait
    }

    pub(super) fn show_spells(&mut self, visit: &mut Visit, wanted: &str) -> Step {
        view::spells(self.world, &self.save, wanted, self.world.region_of(visit.quest));
        Step::Wait
    }

    pub(super) fn show_commands(&mut self, _: &mut Visit, _: &str) -> Step {
        page(&[Shot::BIG], &|_| {
            ui::rule();
            spread(|| {
                print_commands(self);
                if !self.is_guest {
                    may_break();
                    view::tips(self.world);
                }
            });
        });
        Step::Wait
    }

    pub(super) fn ask_echoes(&mut self, _: &mut Visit, _: &str) -> Step {
        if self.echoes().is_none() { Step::Leave(super::Flow::Quit) } else { Step::Wait }
    }

    fn watch(&self, show: &view::Show) -> Option<()> {
        play_while(&*show.film, show.stage, &|| !self.input.is_waiting() && !self.input.is_closed());
        self.input.enter()
    }

    pub(super) fn show_code(&mut self, visit: &mut Visit, place: &str) -> Step {
        let is_cleared = |region: &&'static Region| self.save.has_cleared(region);
        let wanted = self.save.quest_at(self.world, place).unwrap_or(visit.quest);
        let here = Some(self.world.region_of(wanted)).filter(is_cleared);
        let last = self.world.regions().filter(|region| place.is_empty() && is_cleared(region)).last();
        match here.or(last).and_then(|region| view::code(self.world, &self.save, region)) {
            Some(show) => {
                self.present(&show);
                self.tell(Event::new(What::Read));
            }
            None => say(2, "Clear the region first. Then you see a piece of this game that you can read.", soft),
        }
        Step::Wait
    }

    pub(super) fn show_sky(&mut self, visit: &mut Visit, place: &str) -> Step {
        let there = self.save.quest_at(self.world, place).unwrap_or(visit.quest);
        let show = view::sky(self.world, &self.save, self.world.region_of(there));
        self.watch(&show).map_or(Step::Leave(super::Flow::Quit), |()| Step::Wait)
    }

    pub(super) fn show_me(&mut self, _: &mut Visit, _: &str) -> Step {
        let show = view::me(self.world, &self.save);
        self.present(&show);
        Step::Wait
    }

    pub(super) fn make_a_card(&mut self, _: &mut Visit, _: &str) -> Step {
        let place = files::save_folder().join("card.svg");
        match std::fs::write(&place, view::card(self.world, &self.save)) {
            Ok(()) => {
                out!("\n  {} {}", gold("▸"), file_link(&place, link(files::short(&place))));
                say(
                    2,
                    "This picture shows your crab and what you have won. Put it into the README of your GitHub page. Type `card` again for a new one.",
                    soft,
                );
            }
            Err(problem) => say(2, &format!("That did not work: {problem}"), gold),
        }
        Step::Wait
    }

    pub(super) fn name_the_crab(&mut self, _: &mut Visit, name: &str) -> Step {
        let name: String = name.chars().filter(|sign| !sign.is_control()).take(LONGEST_NAME).collect();
        if name.is_empty() {
            say(
                2,
                &format!(
                    "Your crab is called **{}**. Give it another name like this: `name Olaf`.",
                    self.save.crab_name()
                ),
                soft,
            );
            return Step::Wait;
        }
        self.save.name = name;
        self.store();
        say(2, &format!("Nice to meet you, **{}**.", self.save.name), gold);
        Step::Wait
    }

    pub(super) fn wear_a_hat(&mut self, visit: &mut Visit, hat: &str) -> Step {
        let art = &self.world.art;
        let hat = hat.to_lowercase();
        if !hat.is_empty() && !art.hats().any(|known| known == hat) {
            say(2, "Nobody here knows this hat. `me` shows the ones that you have.", gold);
            return Step::Wait;
        }
        if !hat.is_empty() && !self.save.has_hat(art, &hat) {
            say(2, "You don't have this hat yet. Look into every chest, and come on special days.", gold);
            return Step::Wait;
        }
        self.save.hat = hat;
        self.store();
        self.show_me(visit, "")
    }

    pub(super) fn show_reef(&mut self, _: &mut Visit, _: &str) -> Step {
        let show = view::reef(self.world, &self.save);
        self.watch(&show).map_or(Step::Leave(super::Flow::Quit), |()| Step::Wait)
    }

    pub(super) fn show_parade(&mut self, _: &mut Visit, _: &str) -> Step {
        if let Some(show) = view::parade(self.world, &self.save, None) {
            self.present(&show);
        }
        Step::Wait
    }

    pub(super) fn rest(&mut self, _: &mut Visit, _: &str) -> Step {
        let show = view::campfire(self.world, &self.save, REST);
        let start = Instant::now();
        if self.watch(&show).is_none() {
            return Step::Leave(super::Flow::Quit);
        }
        self.awake = Instant::now();
        if start.elapsed() < REST {
            say(2, "That was short, but it helps. Stay for 3 minutes, and your next win gives more XP.", soft);
            return Step::Wait;
        }
        self.save.rested = 1;
        self.tell(Event::new(What::Rested).with("minutes", start.elapsed().as_secs() / 60));
        self.store();
        view::voice(&self.voice);
        say(2, "You are rested. Your next win gives 50% more XP.", gold);
        Step::Wait
    }

    pub(super) fn turn_sound(&mut self, _: &mut Visit, _: &str) -> Step {
        self.save.sound = 1 - self.save.sound.min(1);
        self.store();
        self.sing("chest");
        say(2, if self.save.sound > 0 { "Sound is on." } else { "Sound is off." }, soft);
        Step::Wait
    }

    pub(super) fn choose_skin(&mut self, _: &mut Visit, name: &str) -> Step {
        if ui::wear(name) {
            self.save.skin = name.to_string();
            self.store();
        }
        view::skins();
        Step::Wait
    }
}
