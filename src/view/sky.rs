use super::moments::Show;
use crate::player::{Save, today};
use crate::scene::{Figure, Sky};
use crate::ui::*;
use crate::world::{Quest, Region, World};

const FADING: f32 = 0.3;
const LISTED: usize = 4;

pub fn sky(world: &World, save: &Save, here: &Region) -> Show {
    let act = world.act_of(here);
    let light = |quest: &Quest| save.light(&quest.id, today());
    let figure = |region: &Region| {
        let (name, drawing) = world.figures.get(&region.folder).cloned().unwrap_or_default();
        Figure { name, drawing, stars: region.quests.iter().map(light).collect() }
    };
    let sky = |room: usize| Sky { figures: act.regions.iter().map(figure).collect(), room };
    let quests = || act.regions.iter().flat_map(|region| &region.quests);
    let fading: Vec<&Quest> = quests().filter(|quest| light(quest).is_some_and(|light| light < FADING)).collect();
    let stage = page(&[Shot::BIG, Shot::SMALL], &|shot| {
        let known = quests().filter(|quest| light(quest).is_some()).count();
        rule_with(&bold(gold("THE NIGHT SKY")), &soft(format!("{} · {known}/{} stars", act.title, quests().count())));
        match shot.size {
            Size::Big if !plain() => stage(&sky(page_width() - 1), shot),
            _ => {
                for region in &act.regions {
                    let stars: String = region.quests.iter().map(|quest| sign(light(quest))).collect();
                    let name = world.figures.get(&region.folder).map_or("", |(name, _)| name);
                    out!("  {} {stars}", fit(name, 18));
                }
            }
        }
        let names: Vec<&str> =
            fading.iter().map(|quest| quest.brief.settings.skill.name.as_str()).take(LISTED).collect();
        match names[..] {
            [] => say(2, "Every star is a skill. A right answer makes it bright, and time makes it fade.", soft),
            _ => say(
                2,
                &format!("They fade: **{}**. Type `echo` to make them shine again.", names.join("**, **")),
                as_is,
            ),
        }
        say(2, "Another part of the sky: `sky 9`.", soft);
        rule();
    });
    super::press_enter("to go on");
    let room = stage.map_or(1, |stage| stage.room);
    Show { stage, film: Box::new(sky(room)), tune: "" }
}

fn sign(light: Option<f32>) -> String {
    match light {
        None => soft("·"),
        Some(light) if light < FADING => bad("."),
        Some(_) => gold("*"),
    }
}
