use super::Game;
use crate::chronicle;
use crate::date::Date;
use crate::dice;
use crate::player::{Event, What, awards, today};
use crate::ui::{as_is, gold, heading, say, set_weather};
use crate::view;

impl Game {
    pub(super) fn hears_a_secret(&mut self, line: &str) -> bool {
        let word = line.trim().to_lowercase();
        let Some(secret) = self.world.secrets.iter().find(|secret| secret.word == word) else { return false };
        say(2, &secret.answer, as_is);
        let award = awards(self.world).into_iter().find(|award| award.id == format!("secret_{word}"));
        if let Some(award) = award.filter(|award| self.save.awards.insert(award.id.clone())) {
            self.save.xp += award.xp;
            self.tell(Event::new(What::Secret));
            self.store();
            view::award(&award);
            view::voice(&self.voice);
        }
        true
    }

    pub(super) fn greet_the_season(&mut self) -> bool {
        let Some(season) = self.world.season(Date::of(today())) else { return false };
        set_weather(&season.falls);
        let is_new = self.save.hats.insert(season.hat.clone());
        if is_new {
            out!();
            heading(&season.name.to_uppercase());
            say(2, &season.words, as_is);
            say(2, &format!("A new hat waits for you. Type `hat {}`.", season.hat), gold);
        }
        is_new
    }

    pub(super) fn tell(&mut self, event: Event) {
        let event = event.with("name", self.save.crab_name());
        let name = event.name();
        self.save.feel(self.world.points.get(&name).copied().unwrap_or_default());
        let tries: u32 = self.save.tries.values().sum();
        let seed = dice::hash(format!("{name} {} {tries} {}", self.save.xp, self.voice).as_bytes()) as usize;
        let pick = |lines: Option<&'static Vec<String>>, last: &str| {
            let fresh: Vec<&String> = lines?.iter().filter(|line| *line != last).collect();
            fresh.get(seed % fresh.len().max(1)).copied()
        };
        if let Some(line) = pick(self.world.chronicle.get(&name), "").filter(|_| !self.is_guest) {
            let _ = chronicle::write(&event.fill(line));
        }
        if let Some(line) = pick(self.world.voices.get(&name), &self.voice) {
            self.voice = line.clone();
        }
    }
}
