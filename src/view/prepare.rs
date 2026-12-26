use super::spells::{STAR, spell};
use crate::drill::letter;
use crate::player::{CARDS, OATH_TRIES, Oath, Save};
use crate::ui::*;
use crate::world::{Quest, Region, World};

pub fn oath(oath: Oath) -> String {
    match oath {
        Oath::NoHint => "I will not use a hint.".into(),
        Oath::FewTries => format!("I will need {OATH_TRIES} tries at most."),
    }
}

pub fn pack(world: &World, save: &Save, boss: &Quest) {
    let region = world.region_of(boss);
    page(&[Shot::BIG], &|_| {
        rule_with(&bold(gold("PACK YOUR BAG")), &soft(format!("for {}", boss.brief.title)));
        spread(|| {
            for (place, quest) in region.quests.iter().filter(|quest| !quest.boss).enumerate() {
                may_break();
                spell(save, quest, &format!("{})", letter(place)), false);
            }
        });
        out!();
        say(2, &format!("Take {CARDS} skills with you. They lie next to you in the fight."), as_is);
        say(2, "Type their letters, like `adf`. Enter takes the ones that you know least.", soft);
        rule();
    });
    put!("  Your skills: ");
    flush();
}

pub fn swear(quest: &Quest) {
    page(&[Shot::BIG], &|_| {
        rule_with(&bold(gold("SWEAR AN OATH?")), &soft(&quest.brief.title));
        out!();
        for (place, choice) in [Oath::NoHint, Oath::FewTries].into_iter().enumerate() {
            say_after(2, &format!("{}) ", letter(place)), bold, &oath(choice), as_is);
        }
        out!();
        say(2, "If you keep it, the boss gives double XP. If you break it, you lose nothing.", soft);
        say(2, "Type a letter, or press Enter to fight without an oath.", soft);
        out!();
        rule();
    });
    put!("  Your oath: ");
    flush();
}

pub fn equipment(save: &Save, region: &Region, boss: &Quest) {
    if let Some((sworn, holds)) = save.oath_for(boss).zip(save.keeps_oath(boss)) {
        let (sign, note) = if holds { (gold("◈"), "") } else { (soft("◈"), " It is broken.") };
        out!("\n  {sign} {}", soft(format!("Your oath: {}{note}", oath(sworn))));
    }
    let cards = save.cards(region);
    if save.has_packed(boss) && !cards.is_empty() {
        out!();
        heading("YOUR BAG");
        cards.iter().for_each(|quest| spell(save, quest, STAR, false));
    }
}
