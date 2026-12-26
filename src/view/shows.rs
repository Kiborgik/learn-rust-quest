use super::lines::several;
use super::moments::Show;
use crate::player::Save;
use crate::scene::{Parade, Reef};
use crate::ui::*;
use crate::world::{Act, Beast, Quest, World};
use std::cmp::Reverse;

const GUESTS: usize = 14;
const REEF_ROWS: usize = 20;
const TAME: usize = 3;

pub fn reef(world: &'static World, save: &Save) -> Show {
    let regions: Vec<_> = world.regions().collect();
    let growth = |quests: &[Quest]| {
        let won = quests.iter().filter(|quest| save.done.contains(&quest.id)).count();
        (won as f32 / quests.len() as f32, won == quests.len())
    };
    let plants: Vec<(f32, bool)> = regions.iter().map(|region| growth(&region.quests)).collect();
    let fish = world.beasts.iter().filter(|beast| save.is_tame(&beast.code)).count();
    let bosses = regions.iter().filter_map(|region| region.boss());
    let animals = bosses.filter(|boss| save.done.contains(&boss.id)).count();
    let coins = save.golden.len();
    let green = plants.iter().filter(|(growth, _)| *growth > 0.0).count();
    let film = |room: usize| Reef {
        plants: plants.clone(),
        fish,
        animals,
        gold: coins,
        schools: world.art.swimmers("fish"),
        giants: world.art.swimmers("animal"),
        room,
        rows: REEF_ROWS,
    };
    let stage = page(&[Shot::BIG, Shot::SMALL], &|shot| {
        rule_with(&bold(gold("YOUR REEF")), "");
        if shot.size == Size::Big && !plain() {
            stage(&film(page_width() - 1), shot);
        }
        let parts =
            [several(green, "plant"), format!("{fish} fish"), several(animals, "big animal"), several(coins, "coin")];
        flow(2, &parts.map(bold), &soft(" · "));
        say(
            2,
            "A region is a plant, and it grows with every win. A tame monster becomes a fish, a boss a big animal, a golden goal a coin.",
            soft,
        );
        rule();
    });
    super::press_enter("to go on");
    Show { stage, film: Box::new(film(stage.map_or(40, |stage| stage.room.max(40)))), tune: "" }
}

pub fn parade(world: &World, save: &Save, act: Option<&Act>) -> Option<Show> {
    let mut beaten: Vec<(&Beast, usize)> = world
        .beasts
        .iter()
        .map(|beast| (beast, save.times_beaten(&beast.code)))
        .filter(|(_, times)| *times > 0)
        .collect();
    if beaten.is_empty() {
        say(2, "You have not beaten a monster yet. The parade waits for its first guest.", soft);
        return None;
    }
    beaten.sort_by_key(|(_, times)| Reverse(*times));
    let art = &world.art;
    let guest = |(beast, times): &(&Beast, usize)| {
        let face = if *times >= TAME { beast.face.tame() } else { beast.face.clone() };
        (beast.name.clone(), art.monster(&face))
    };
    let guests: Vec<_> = beaten.iter().take(GUESTS).map(guest).collect();
    let crab = art.crab(&art.look(save.xp, &save.hat), "proud", 0);
    let film = |room: usize| Parade { crab: crab.clone(), guests: guests.clone(), room };
    let title = act.map_or("THE PARADE".to_string(), |act| format!("{} IS OVER", act.title.to_uppercase()));
    let stage = page(&[Shot::BIG, Shot::SMALL], &|shot| {
        rule_with(&bold(gold(&title)), &soft("everybody that you beat walks by"));
        match shot.size {
            Size::Big if !plain() => stage(&film(page_width() - 1), shot),
            _ => say(2, &film(40).in_words(), as_is),
        }
        numbers(
            save,
            act.map_or_else(
                || world.quests().collect(),
                |act| act.regions.iter().flat_map(|region| &region.quests).collect(),
            ),
            beaten.len(),
        );
    });
    Some(Show { stage, film: Box::new(film(stage.map_or(40, |stage| stage.room.max(40)))), tune: "fallen" })
}

fn numbers(save: &Save, quests: Vec<&Quest>, beaten: usize) {
    let tries = |quest: &&&Quest| save.tries.get(&quest.id).copied().unwrap_or(0);
    let count =
        |set: &std::collections::BTreeSet<String>| quests.iter().filter(|quest| set.contains(&quest.id)).count();
    let facts = [
        (count(&save.done).to_string(), "quests won"),
        (quests.iter().map(|quest| tries(&quest)).sum::<u32>().to_string(), "times saved and tried"),
        (beaten.to_string(), "kinds of monsters beaten"),
        (count(&save.first_try).to_string(), "won with the first try"),
        (count(&save.golden).to_string(), "golden goals"),
        (count(&save.quiz_right).to_string(), "quiz questions right"),
    ];
    out!();
    let parts: Vec<String> = facts
        .iter()
        .filter(|(number, _)| number != "0")
        .map(|(number, what)| format!("{} {}", bold(you(number)), soft(what)))
        .collect();
    flow(2, &parts, &soft(" · "));
    if let Some(longest) = quests.iter().max_by_key(tries).filter(|quest| tries(quest) > 1) {
        let text =
            format!("Your longest fight: **{} {}**, {} tries.", longest.code, longest.brief.title, tries(&longest));
        say(2, &text, as_is);
    }
}
