use super::moments::Show;
use super::question::question;
use super::win::share_of_rank;
use crate::drill::{Answer, Kind, Question};
use crate::player::Save;
use crate::scene::{Blow, Duel, Dungeon, Fighter, Meter, Victory, climb};
use crate::ui::*;
use crate::world::{Beast, World};

const ROOM: usize = 48;
const CLIMB: usize = 14;

pub struct Encounter<'a> {
    pub world: &'a World,
    pub save: &'a Save,
    pub lead: &'a str,
    pub question: &'a Question,
    pub answer: Option<&'a Answer>,
    pub from: u32,
    pub voice: &'a str,
    pub dungeon: Option<Dungeon>,
}

impl Encounter<'_> {
    fn foe(&self) -> &Beast {
        self.world.monster(&self.question.who)
    }

    fn film(&self, room: usize, size: Size) -> Box<dyn Film> {
        if let Some(dungeon) = &self.dungeon {
            return Box::new(Dungeon { size, ..dungeon.clone() });
        }
        let (art, foe) = (&self.world.art, self.foe());
        let look = art.look(self.save.xp, &self.save.hat);
        if self.answer.is_some_and(|answer| answer.is_right) {
            let ending = if matches!(self.question.kind, Kind::Say) { "THANKS YOU" } else { "IS GONE" };
            return Box::new(Victory {
                crab: [0, 1].map(|pose| art.crab(&look, "happy", pose)),
                foe: art.monster(&foe.face),
                poof: art.prop("poof", 0).to_vec(),
                banner: format!("★ {} {ending} ★", foe.name.to_uppercase()),
                climb: climb(self.from, self.save.xp, CLIMB, share_of_rank),
                size,
                room: room.min(ROOM),
            });
        }
        let (mood, blow, shout) =
            if self.answer.is_some() { ("hurt", Blow::Ouch, "OUCH!") } else { ("shocked", Blow::Arrives, "") };
        let meter = |label: String| Meter { before: 1, left: 1, total: 1, label };
        let crab = Fighter {
            name: self.save.crab_name().to_string(),
            mini: "🦀".into(),
            drawing: art.crab(&look, mood, 0),
            meter: meter(format!("{} XP", self.save.xp)),
            role: Role::You,
        };
        let foe = Fighter {
            name: foe.name.clone(),
            mini: foe.face.mini(),
            drawing: art.monster(&foe.face),
            meter: meter("1 question".into()),
            role: Role::Foe,
        };
        Box::new(Duel::new(crab, foe, blow, shout, room, size))
    }

    pub fn page(&self) -> Show {
        let stage = page(&[Shot::BIG, Shot::SMALL], &|shot| {
            let quest = self.question.quest;
            rule_with(&bold(bad(self.lead)), &soft(format!("{} {}", quest.code, quest.brief.title)));
            let scene = || {
                stage(&*self.film(cols(), shot.size), shot);
                if self.answer.is_some() {
                    super::voice(self.voice);
                } else {
                    out!();
                    say(2, &self.foe().meaning, soft);
                }
            };
            pair(scene, || question(self.question, self.answer));
        });
        let (room, size) = stage.map_or((ROOM, Size::Small), |stage| (stage.room, stage.size));
        Show { stage, film: self.film(room, size), tune: if self.answer.is_some() { "" } else { "boss" } }
    }
}
