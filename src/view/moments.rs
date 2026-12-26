use super::hud;
use super::lines::{self, several};
use crate::check::{Report, Verdict};
use crate::player::{Award, Chest, Day, Gift, RANKS, Save, rank_index, today};
use crate::scene::{Campfire, Curtain, Evolve, Hatch, Treasure};
use crate::ui::*;
use crate::world::{Drawing, Quest, Region, World, width};
use std::time::{Duration, Instant};

const LISTED: usize = 8;
const MAP_ROOM: usize = 48;
const CRAB: usize = 17;

pub struct Show {
    pub stage: Option<Stage>,
    pub film: Box<dyn Film>,
    pub tune: &'static str,
}

pub fn welcome(world: &World) -> Show {
    let art = &world.art;
    let prop = |name: &str, pose: usize| art.prop(name, pose).to_vec();
    let film = Hatch {
        egg: prop("egg", 0),
        cracked: prop("egg", 1),
        poof: prop("poof", 0),
        crab: art.crab(&art.look(0, ""), "happy", 0),
        logo: prop("logo", 0),
    };
    let stage = page(&[Shot::BIG, Shot::SMALL], &|shot| {
        rule();
        match shot.size {
            _ if plain() => out!("  RUST QUEST"),
            Size::Big => stage(&film, shot),
            Size::Small => film.logo.iter().for_each(|row| out!("  {}", bold(you(row)))),
        }
        out!();
        for line in world.words("Welcome") {
            say(2, line, as_is);
        }
        out!();
        for (key, what) in lines::FIRST_KEYS {
            out!("  {}  {what}", bold(format!("{key:<4}")));
        }
        rule();
    });
    Show { stage, film: Box::new(film), tune: "" }
}

pub fn tips(world: &World) {
    heading("GOOD TO KNOW");
    for tip in world.words("Tips") {
        say_after(2, "• ", soft, tip, soft);
    }
}

pub fn press_enter(what: &str) {
    out!();
    say(2, &format!("Press Enter {what}."), |s| bold(good(s)));
}

pub fn entrance(world: &World, save: &Save, quest: &Quest) -> Option<Show> {
    let region = world.region_of(quest);
    let act = world.act_of(region);
    let untouched = |region: &Region| region.quests.iter().all(|q| !save.done.contains(&q.id));
    let is_boss = quest.boss && !save.done.contains(&quest.id);
    if is_boss {
        return Some(boss_entrance(world, save, quest));
    }
    if !untouched(region) {
        return None;
    }
    let is_new_act = act.regions.iter().all(untouched);
    let title = if is_new_act { bold(gold(&act.title)) } else { soft(&act.title) };
    Some(land_page(world, save, region, &title, &|| {
        heading(if world.is_hidden(region) { "SECRET REGION" } else { "NEW REGION" });
        out!("  {}", bold(foe(&region.name)));
        say(2, &region.topic, as_is);
        out!("\n  {}\n", hud::path(region, save, &quest.id));
        let xp: u32 = region.quests.iter().map(|q| q.xp).sum();
        let boss = region.boss().map_or("none", |b| &b.brief.title);
        say(2, &format!("{} · {xp} XP · boss: {boss}", several(region.quests.len(), "quest")), soft);
        out!("  {} {}", soft("▸"), hud::notes_link(region));
    }))
}

fn land_page(world: &World, save: &Save, region: &Region, title: &str, words: &dyn Fn()) -> Show {
    let lands = super::lands(world, save, region, MAP_ROOM.min(cols()));
    let stage = page(&[Shot::BIG, Shot::SMALL], &|shot| {
        rule_with(title, "");
        let picture = || {
            if shot.size == Size::Big && !plain() {
                stage(&lands, shot);
            }
        };
        pair(picture, words);
        rule();
    });
    Show { stage, film: Box::new(lands), tune: "right" }
}

pub fn region_cleared(world: &World, save: &Save, region: &Region) -> Show {
    land_page(world, save, region, &bold(gold("REGION CLEARED")), &|| {
        out!("  {} {}", good("✔"), bold(&region.name));
        out!("  {}\n", hud::progress_bar(world, save));
        if let Some(next) = save.upcoming(world, 0).map(|quest| world.region_of(quest)) {
            out!("  {} {}", soft("Next:"), bold(&next.name));
            say(2, &next.topic, soft);
        }
    })
}

fn boss_entrance(world: &World, save: &Save, quest: &Quest) -> Show {
    let art: Drawing = quest.brief.art.iter().flat_map(|art| art.lines().map(String::from)).collect();
    let film = Curtain {
        art: art.clone(),
        title: quest.brief.title.to_uppercase(),
        room: width(&art).max(MAP_ROOM.min(cols())),
    };
    let stage = page(&[Shot::BIG, Shot::SMALL], &|shot| {
        hud::top(world, save, quest);
        out!("\n  {}\n", bold(bad("⚠ A BOSS BLOCKS THE ROAD ⚠")));
        match shot.size {
            Size::Big => stage(&film, shot),
            Size::Small => out!("  {}", bold(foe(&quest.brief.title))),
        }
        out!();
        rule();
    });
    Show { stage, film: Box::new(film), tune: "boss" }
}

pub fn rank_up(world: &World, save: &Save, from: u32) -> Show {
    let art = &world.art;
    let [old, new] = [from, save.xp].map(|xp| art.crab(&art.look(xp, &save.hat), "proud", 0));
    let film = Evolve { old, new, room: MAP_ROOM.min(cols()) };
    let index = rank_index(save.xp);
    let stage = page(&[Shot::BIG], &|shot| {
        rule_with(&bold(gold("▲ RANK UP ▲")), "");
        if !plain() {
            stage(&film, shot);
        }
        out!("\n  You are now {}.", bold(you(RANKS[index].name)));
        if let Some(next) = RANKS.get(index + 1) {
            say(2, &format!("Next: {} at {} XP", next.name, next.xp), soft);
        }
        out!();
        rule();
    });
    Show { stage, film: Box::new(film), tune: "rank" }
}

pub const NOW_CLEAN: &str = "This time you didn't need a hint. Now it counts as a win without one.";
pub const NO_NEW_XP: &str = "You have won this quest before, so it gives no XP again.";
pub const OWN_QUEST: &str = "Quests that you wrote give no XP.";

pub fn campfire(world: &World, save: &Save, goal: Duration) -> Show {
    let art = &world.art;
    let film = Campfire {
        crab: art.crab(&art.look(save.xp, &save.hat), "asleep", 0),
        friend: save.friend().map(|code| world.monster(code).face.tame().mini()).unwrap_or_default(),
        moon: art.prop("moon", 0).to_vec(),
        sun: art.prop("sun", 0).to_vec(),
        since: Instant::now(),
        goal,
        room: MAP_ROOM.min(cols()),
    };
    let stage = page(&[Shot::BIG, Shot::SMALL], &|shot| {
        rule_with(&bold(gold("CAMPFIRE")), "");
        let words = || {
            out!();
            say(2, world.say("Campfire", save.xp as usize), as_is);
            out!();
            say(2, "When the moon has crossed the sky, you are rested. That takes 3 minutes.", soft);
            say(2, "Your next win gives 50% more XP then.", soft);
        };
        match shot.size {
            Size::Big if !plain() => pair(|| stage(&film, shot), words),
            _ => words(),
        }
        rule();
    });
    press_enter("to go on");
    Show { stage, film: Box::new(film), tune: "" }
}

pub fn chest(world: &World, chest: &Chest) -> Show {
    let art = &world.art;
    let [closed, open] = [0, 1].map(|pose| art.prop("chest", pose).to_vec());
    let (gift, words) = match &chest.gift {
        Gift::Xp(xp) => (vec![], format!("+{xp} XP")),
        Gift::Torch => (art.prop("torch", 0).to_vec(), "a torch".to_string()),
        Gift::Hat(hat) => (art.hat(hat), format!("a hat: {hat}")),
    };
    let more = match &chest.gift {
        Gift::Xp(_) => String::new(),
        Gift::Torch => TORCH.to_string(),
        Gift::Hat(hat) => format!("Type `hat {hat}` to wear it."),
    };
    let film = Treasure { closed, open, gift, words, room: MAP_ROOM.min(cols()) };
    let stage = page(&[Shot::BIG, Shot::SMALL], &|shot| {
        rule_with(&bold(gold("A CHEST")), "");
        let story = || {
            if let Some((fact, source)) = &chest.fact {
                heading("TRUE STORY");
                say(2, fact, as_is);
                out!("  {}\n", soft(cut(source.trim_prefix("https://"), cols() - 2)));
            }
            say(2, &more, soft);
        };
        match shot.size {
            Size::Big if !plain() => pair(|| stage(&film, shot), story),
            _ => {
                out!("  {}\n", bold(gold(film.in_words())));
                story();
            }
        }
        rule();
    });
    Show { stage, film: Box::new(film), tune: "chest" }
}

pub fn victory_words(quest: &Quest) {
    if !quest.brief.victory.is_empty() {
        print_blocks(&quest.brief.victory, 2);
        out!();
    }
}

pub fn result(report: &Report) {
    let Verdict::Passed { output } = &report.verdict else { return };
    if let Some(tests) = report.tests {
        out!("  {}", good(format!("✔ {} passed", several(tests.passed, "test"))));
        out!();
    } else if !output.trim().is_empty() {
        let lines: Vec<&str> = output.trim().lines().collect();
        for line in lines.iter().take(LISTED) {
            out!("  {} {}", good("▸"), cut(line, cols() - 4));
        }
        if lines.len() > LISTED {
            out!("    {}", soft(format!("...and {} more", several(lines.len() - LISTED, "line"))));
        }
        out!();
    }
    super::advice(&report.warnings());
}

pub fn award(award: &Award) {
    out!("\n  {} {}  {}", bold(gold("★ TROPHY")), bold(&award.name), gold(format!("+{} XP", award.xp)));
    say(4, &award.about, soft);
}

pub const TORCH: &str = "You found a torch. If you miss a day, it saves your streak.";

pub fn streak(day: &Day, save: &Save) -> Option<String> {
    match day {
        Day::Next => Some(format!("{} days in a row.", save.streak)),
        Day::SavedByTorch => Some(format!("You missed a day, but a torch saved your streak: {} days.", save.streak)),
        Day::Same | Day::Fresh => None,
    }
}

pub fn the_end(world: &World, save: &Save) {
    let art = &world.art;
    page(&[Shot::BIG], &|_| {
        rule();
        if !plain() {
            art.crab(&art.look(save.xp, &save.hat), "proud", 0).iter().for_each(|row| out!("    {}", bold(you(row))));
        }
        out!("\n  {}\n", bold(gold("★ EVERY QUEST COMPLETE ★")));
        out!("  {}\n", hud::progress_bar(world, save));
        say(2, lines::WHAT_NEXT, as_is);
        out!();
        say(2, lines::STILL_HERE, as_is);
        rule();
    });
}

pub fn goodbye(world: &World, save: &Save, quests: usize, xp: u32) {
    let art = &world.art;
    let is_wide = !plain() && cols() > NARROWEST + CRAB;
    let crab = if is_wide { art.crab(&art.look(save.xp, &save.hat), "asleep", 0) } else { vec![] };
    let lead = if is_wide { CRAB } else { 0 };
    let words = capture(cols() - lead - 3, || {
        out!("{}", bold(gold("SEE YOU SOON")));
        if xp > 0 {
            out!("{} {}, {}", bold("This session:"), several(quests, "quest"), gold(format!("+{xp} XP")));
        }
        if save.streak > 1 {
            let when = if save.day == today() { "tomorrow" } else { "today" };
            let text = format!("{} days in a row. Win one quest {when} to keep your streak.", save.streak);
            say(0, &text, gold);
        }
        if let Some(open) = world.quest(&save.at).filter(|quest| !save.done.contains(&quest.id)) {
            say(0, &format!("**{} {}** waits for you.", open.code, open.brief.title), as_is);
        }
        out!("Saved. {} to continue.", bold("cargo run"));
    });
    out!();
    rule();
    for row in 0..crab.len().max(words.lines.len()) {
        let left = crab.get(row).map_or(String::new(), |row| bold(you(row)));
        out!("  {} {}", fit(&left, lead), words.lines.get(row).map_or("", String::as_str));
    }
    out!();
}

pub fn better_order() {
    out!();
    heading("A BETTER ORDER");
    say(2, lines::BETTER_ORDER, as_is);
    say(2, lines::START_AGAIN, soft);
}

pub fn improved_quests(quests: &[&Quest]) {
    out!();
    heading("QUESTS IMPROVED");
    say(
        2,
        &format!(
            "There is a new version of {} that you haven't started. Your own work is safe.",
            several(quests.len(), "quest")
        ),
        soft,
    );
    for quest in quests.iter().take(LISTED) {
        out!("    {} {}", soft(format!("{:<8}", quest.code)), quest.brief.title);
    }
    if quests.len() > LISTED {
        out!("    {}", soft(format!("...and {} more", quests.len() - LISTED)));
    }
}

pub fn echoes_waiting(count: usize) {
    out!();
    heading("ECHOES FROM OLD QUESTS");
    let waiting = several(count, "old quiz question");
    let text = format!("You have {waiting}. Each right answer gives you XP and keeps your streak.");
    say(2, &text, as_is);
    say(2, "Press Enter to answer, or type **skip**.", soft);
}
