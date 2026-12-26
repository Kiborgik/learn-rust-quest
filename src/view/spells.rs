use super::hud;
use crate::player::Save;
use crate::ui::*;
use crate::world::{Block, Quest, Region, Spot, World};

const MOST: usize = 14;
const CHAPTER: usize = 26;
const SHARE: usize = 20;
const WITH_CODE: usize = 3;
const CODE_LINES: usize = 9;

fn example(quest: &Quest) -> Option<&str> {
    quest.brief.lesson.iter().find_map(|block| match block {
        Block::Code { tag, body } if tag == "rust" && body.lines().count() <= CODE_LINES => Some(body.as_str()),
        _ => None,
    })
}

pub const STAR: &str = "✦";

pub fn spell(save: &Save, quest: &Quest, sign: &str, has_code: bool) {
    let skill = &quest.brief.settings.skill;
    let name = bold(gold(&skill.name));
    out!("  {} {name}  {}", bold(sign), soft(&quest.code));
    say(4, &skill.sentence, as_is);
    if let Some(own) = save.taught.get(&quest.id) {
        say(4, &format!("You: \"{own}\""), good);
    }
    if let Some(code) = example(quest).filter(|_| has_code) {
        out!();
        highlight(code).iter().for_each(|line| out!("    {} {line}", soft("│")));
        out!();
    }
}

pub fn spells(world: &World, save: &Save, wanted: &str, here: &Region) {
    let is_known = |quest: &&Quest| save.done.contains(&quest.id);
    let region = match world.find(wanted) {
        _ if wanted.is_empty() => Some(here),
        Some(Spot::Region(region)) => Some(region),
        _ => None,
    };
    let count = world.quests().filter(is_known).count();
    page(&[Shot::BIG], &|_| {
        rule_with(&bold(gold("SKILL BOOK")), &soft(format!("{count}/{}", world.quests().count())));
        match region {
            Some(region) => chapter(world, save, region),
            None => search(world, save, wanted),
        }
        out!();
        say(2, "Every quest that you win adds a skill. `book 3` opens region 3, `book vec` looks for a word.", soft);
    });
}

fn chapter(world: &World, save: &Save, region: &Region) {
    pair(
        || {
            heading(&region.name);
            for quest in &region.quests {
                match save.done.contains(&quest.id) {
                    true => spell(save, quest, STAR, false),
                    false => out!("  {} {}  {}", soft("·"), soft("? ? ?"), soft(&quest.code)),
                }
            }
        },
        || {
            heading("ALL CHAPTERS");
            let name = CHAPTER.min(cols() - SHARE);
            for region in world.regions() {
                let known = region.quests.iter().filter(|quest| save.done.contains(&quest.id)).count();
                if known > 0 {
                    let number = format!("{:>2}", region.number);
                    out!(
                        "  {} {} {}",
                        soft(number),
                        fit(&cut(&region.name, name), name),
                        hud::share(known, region.quests.len())
                    );
                }
            }
        },
    );
}

fn search(world: &World, save: &Save, wanted: &str) {
    let word = wanted.to_lowercase();
    let has = |text: &str| text.to_lowercase().contains(&word);
    let fits = |quest: &&Quest| {
        let skill = &quest.brief.settings.skill;
        has(&skill.name) || has(&skill.sentence) || has(&quest.brief.title)
    };
    let known = world.quests().filter(|quest| save.done.contains(&quest.id));
    let found: Vec<&Quest> = known.filter(fits).collect();
    heading(&format!("{} for \"{wanted}\"", super::several(found.len(), "skill")));
    for quest in found.iter().take(MOST) {
        spell(save, quest, STAR, found.len() <= WITH_CODE);
    }
    if found.len() > MOST {
        out!("  {}", soft(format!("...and {} more", found.len() - MOST)));
    }
}
