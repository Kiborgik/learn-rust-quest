use super::{hud, lines};
use crate::player::{Award, Save, awards};
use crate::ui::*;
use crate::world::{Quest, Region, World};

pub fn map(world: &World, save: &Save, here: Option<&Region>) {
    let awards = awards(world);
    let widest = world.regions().map(|r| r.quests.len()).max().unwrap_or(0);
    println!("  {}  {}", bold("🗺  WORLD MAP"), hud::progress_bar(world, save));
    for act in &world.acts {
        println!("\n  {}", bold(cyan(&act.title)));
        for region in &act.regions {
            let current = here.is_some_and(|h| h.number == region.number);
            let mine: Vec<&Award> = awards.iter().filter(|a| a.region == Some(region.number)).collect();
            line(world, save, region, current, widest, &mine);
            if current {
                details(save, region, &mine);
            }
        }
    }
    println!();
    say(2, lines::MAP_LEGEND, dim);
    println!("\n  {}", bold("🏆 MILESTONES"));
    for award in awards.iter().filter(|a| a.region.is_none()) {
        trophy(save, award, 2);
    }
    println!("\n  {}", dim(stats(world, save)));
}

fn line(world: &World, save: &Save, region: &Region, here: bool, widest: usize, mine: &[&Award]) {
    let done = region.quests.iter().filter(|q| save.done.contains(&q.id)).count();
    let (mark, name): (String, Style) = match done {
        _ if done == region.quests.len() => (green("✔"), as_is),
        _ if here => (yellow("▶"), |s| bold(s)),
        0 => (dim("·"), |s| dim(s)),
        _ => (dim("·"), as_is),
    };
    let won = mine.iter().filter(|a| save.awards.contains(&a.id)).count();
    let trophies = if won > 0 { yellow(format!("  🏆{won}")) } else { String::new() };
    let secret = if world.is_hidden(region) { " 🗝" } else { "" };
    let gap = " ".repeat(widest - region.quests.len());
    let number = dim(format!("{:>2}", region.number));
    println!(
        "  {mark} {number} {}{gap} {}{secret}{trophies}",
        hud::pips(region, save, &save.at),
        name(region.name.clone())
    );
}

fn details(save: &Save, region: &Region, mine: &[&Award]) {
    say(7, &region.topic, dim);
    for quest in &region.quests {
        let title = &quest.brief.title;
        let done = save.done.contains(&quest.id);
        let (mark, title) = if done {
            (green("✔"), title.clone())
        } else if save.at == quest.id {
            (yellow("▶"), bold(title))
        } else {
            (dim("·"), dim(title))
        };
        let badges = [(&save.quiz_right, " 🧠"), (&save.first_try, " 🎯"), (&save.hinted, " 💡")];
        let earned = badges.iter().filter(|(set, _)| done && set.contains(&quest.id));
        let badges: String = earned.map(|(_, icon)| *icon).collect();
        println!("       {mark} {} {title}{badges}", dim(format!("{:<8}", quest.code)));
    }
    let can_repeat = |q: &&Quest| save.done.contains(&q.id) && save.hinted.contains(&q.id) && !q.is_staged();
    if let Some(quest) = region.quests.iter().find(can_repeat) {
        let how = format!("You won with a hint. To win without one, type `go {}`, then `restore`.", quest.code);
        say_after(7, "💡 ", as_is, &how, dim);
    }
    println!("       📖 {}", hud::notes_link(region));
    for award in mine {
        trophy(save, award, 7);
    }
}

fn trophy(save: &Save, award: &Award, indent: usize) {
    let (icon, style): (&str, Style) =
        if save.awards.contains(&award.id) { ("🏆 ", yellow) } else { ("🔒 ", |s| dim(s)) };
    say_after(indent, icon, as_is, &format!("{}: {}", award.name, award.about), style);
}

fn stats(world: &World, save: &Save) -> String {
    let beasts = world.beasts.iter().filter(|b| save.beasts.contains_key(&b.code)).count();
    [
        format!("best streak {}", save.best_streak),
        format!("first tries {}", save.first_try.len()),
        format!("echoes {}", save.echoes_right),
        format!("beasts {beasts}/{}", world.beasts.len()),
    ]
    .join(" · ")
}
