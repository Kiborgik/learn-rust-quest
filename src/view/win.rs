use super::hud::{self, title};
use super::moments::Show;
use super::question::question;
use crate::check::{Golden, Report, Seal};
use crate::drill::{Answer, Question};
use crate::player::{Award, RANKS, Save, rank_index};
use crate::scene::{Victory, climb};
use crate::ui::*;
use crate::world::{Beast, Goal, Quest, World};

const CLIMB: usize = 14;
const WIDEST: usize = 48;

#[derive(Default)]
pub struct Prize {
    pub from: u32,
    pub to: u32,
    pub foe: Option<&'static Beast>,
    pub bonuses: Vec<(String, u32)>,
    pub news: Vec<String>,
    pub awards: Vec<Award>,
    pub golden: Option<(Golden, u32)>,
    pub seals: Vec<(Seal, u32)>,
    pub question: Option<Question>,
    pub answer: Option<Answer>,
    pub is_over: bool,
    pub is_again: bool,
}

pub struct Win<'a> {
    pub world: &'a World,
    pub save: &'a Save,
    pub quest: &'a Quest,
    pub voice: &'a str,
    pub report: &'a Report,
    pub prize: &'a Prize,
}

impl Win<'_> {
    fn banner(&self) -> String {
        match self.prize.foe {
            _ if self.prize.is_again => "★ WON AGAIN ★".into(),
            _ if self.quest.boss => format!("⚔ {} HAS FALLEN ⚔", self.quest.brief.title.to_uppercase()),
            Some(foe) => format!("★ {} IS GONE ★", foe.name.to_uppercase()),
            None => format!("★ {} ★", self.world.say("Won", self.save.done.len())),
        }
    }

    fn film(&self, room: usize, size: Size) -> Box<dyn Film> {
        let art = &self.world.art;
        let look = art.look(self.save.xp, &self.save.hat);
        let foe = self.prize.foe.filter(|_| !self.quest.boss);
        let film = Victory {
            crab: [0, 1].map(|pose| art.crab(&look, "happy", pose)),
            foe: foe.map(|foe| art.monster(&foe.face)).unwrap_or_default(),
            poof: art.prop("poof", 0).to_vec(),
            banner: self.banner(),
            climb: climb(self.prize.from, self.prize.to, CLIMB, share_of_rank),
            size,
            room: room.min(WIDEST),
        };
        if self.prize.is_over { Box::new(Still(Box::new(film))) } else { Box::new(film) }
    }

    pub fn page(&self) -> Show {
        let stage = page(&[Shot::BIG, Shot::SHORT, Shot::SMALL], &|shot| {
            hud::top(self.world, self.save, self.quest);
            pair(|| self.party(shot), || self.gifts(shot));
        });
        let (room, size) = stage.map_or((0, Size::Small), |stage| (stage.room, stage.size));
        let tune = if self.prize.is_over { "" } else { "win" };
        Show { stage, film: self.film(room, size), tune }
    }

    fn party(&self, shot: Shot) {
        let region = self.world.region_of(self.quest);
        let next = region.quests.iter().skip_while(|quest| quest.id != self.quest.id).nth(1);
        title(self.quest, "");
        out!("  {}", hud::path(region, self.save, next.map_or("", |quest| &quest.id)));
        out!();
        stage(&*self.film(cols(), shot.size), shot);
        out!();
        super::voice(self.voice);
        let quest = (!self.prize.is_again).then(|| ("XP".to_string(), self.quest.xp));
        let gains = quest.into_iter().chain(self.prize.bonuses.iter().cloned()).filter(|(_, xp)| *xp > 0);
        let gains: Vec<String> =
            gains.map(|(label, xp)| format!("{} {}", gold(format!("+{xp}")), soft(label))).collect();
        flow(2, &gains, "  ");
        if let Some(next) = RANKS.get(rank_index(self.prize.to) + 1) {
            out!("  {}", soft(format!("{} XP to {}", next.xp - self.prize.to, next.name)));
        }
        self.prize.news.iter().for_each(|text| say(2, text, gold));
        style(&self.prize.seals, self.prize.golden.as_ref(), &self.quest.brief.settings.golden);
        for award in &self.prize.awards {
            super::award(award);
        }
    }

    fn gifts(&self, shot: Shot) {
        let skill = &self.quest.brief.settings.skill;
        heading_with(&format!("{}  {}", bold(gold("NEW SKILL")), bold(&skill.name)), "");
        say(2, &skill.sentence, as_is);
        if let Some(note) = self.save.notes.get(&self.quest.id) {
            say(2, &format!("Your own words: \"{note}\""), soft);
        }
        out!();
        if !shot.is_short {
            super::result(self.report);
            super::victory_words(self.quest);
        }
        if let Some(asked) = &self.prize.question {
            question(asked, self.prize.answer.as_ref());
        }
    }
}

pub fn goal(goal: &Goal) -> String {
    match goal {
        Goal::Short => "not longer than our solution".into(),
        Goal::With(word) => format!("with `{word}`"),
        Goal::Without(word) => format!("without `{word}`"),
    }
}

pub fn style(seals: &[(Seal, u32)], golden: Option<&(Golden, u32)>, wanted: &Goal) {
    let gain = |xp: u32| if xp > 0 { gold(format!(" +{xp} XP")) } else { String::new() };
    let golden = golden.filter(|(golden, _)| golden.is_reached || *wanted != Goal::Short || golden.own > golden.ours);
    let mut reached: Vec<String> = golden
        .iter()
        .filter(|(golden, _)| golden.is_reached)
        .map(|(_, xp)| format!("{} {}{}", bold(gold("★ gold")), show(&goal(wanted)), gain(*xp)))
        .collect();
    let is_done = |(seal, _): &&(Seal, u32)| seal.tip.is_none();
    reached.extend(seals.iter().filter(is_done).map(|(seal, xp)| format!("{} {}{}", good("✔"), seal.tool, gain(*xp))));
    if reached.is_empty() && seals.is_empty() {
        return;
    }
    out!();
    heading("STYLE");
    flow(2, &reached, "  ");
    for (seal, tip) in seals.iter().filter_map(|(seal, _)| Some((seal, seal.tip.as_ref()?))) {
        say_after(2, "· ", soft, &format!("**{}** line {}: {}", seal.tool, tip.place.line, tip.text), soft);
        tip.better.iter().for_each(|line| out!("    {}", good(cut(line, cols() - 4))));
    }
    if let Some((golden, _)) = golden.filter(|(golden, _)| !golden.is_reached) {
        let sizes = if *wanted == Goal::Short {
            format!(" Yours has {} words, ours {}.", golden.own, golden.ours)
        } else {
            String::new()
        };
        say_after(2, "☆ ", soft, &format!("**gold** is still open: {}.{sizes}", goal(wanted)), soft);
    }
}

pub fn share_of_rank(xp: u32) -> f32 {
    let index = rank_index(xp);
    let base = RANKS[index].xp;
    RANKS.get(index + 1).map_or(1.0, |next| (xp - base) as f32 / (next.xp - base) as f32)
}
