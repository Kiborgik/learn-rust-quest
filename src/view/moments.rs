use super::hud;
use super::lines::{self, several};
use crate::check::{Hp, Report, Verdict};
use crate::player::{Award, Day, ECHO_XP, RANKS, Save, today};
use crate::ui::*;
use crate::world::{Quest, Region, World};

const LISTED: usize = 8;

fn art(text: &str, style: Style) {
    if !plain() {
        println!("{}", style(text.to_string()));
    }
}

pub fn welcome() {
    art(lines::CRAB, |s| bold(cyan(s)));
    println!("  {}\n", bold("Welcome to Rust Quest!"));
    say(2, lines::WELCOME, as_is);
    println!();
}

pub fn tips() {
    println!();
    for tip in lines::TIPS {
        say_after(2, "• ", dim, tip, dim);
    }
    if !plain() {
        say_after(2, "• ", dim, "If the colors are hard to read, run `cargo run -- --plain` or set `NO_COLOR=1`.", dim);
    }
}

pub fn press_enter(what: &str) {
    println!("\n  {}", bold(green(format!("Press Enter {what}."))));
}

pub fn entrance(world: &World, save: &Save, quest: &Quest) {
    let region = world.region_of(quest);
    let act = world.act_of(region);
    let untouched = |region: &Region| region.quests.iter().all(|q| !save.done.contains(&q.id));
    if act.regions.iter().all(untouched) {
        println!("  {}\n", bold(cyan(format!("═══ {} ═══", act.title))));
    }
    if untouched(region) {
        let kind = if world.is_hidden(region) { "🗝  SECRET REGION" } else { "🗺  NEW REGION" };
        let xp: u32 = region.quests.iter().map(|q| q.xp).sum();
        let boss = region.boss().map_or("none", |b| &b.brief.title);
        println!("  {}", bold(magenta(format!("{kind} · {}", region.name))));
        say(2, &region.topic, as_is);
        say(2, &format!("{} · {xp} XP · boss: {boss}", several(region.quests.len(), "quest")), dim);
        rule();
    }
    if quest.boss && !save.done.contains(&quest.id) {
        art(quest.brief.art.as_deref().unwrap_or_default(), red);
        println!("  {}", bold(red("⚠ A BOSS BLOCKS THE ROAD ⚠")));
        rule();
    }
}

pub fn win(quest: &Quest, hp: Option<&Hp>, wins: usize) {
    println!();
    if !quest.boss {
        shine("  ", lines::WON[wins % lines::WON.len()], |s| bold(green(s)));
        return;
    }
    if let Some(hp) = hp {
        drain_bar("  👹 Boss HP ", hp.left, hp.total, red);
    }
    rule();
    shine("  ", &format!("⚔ {} HAS FALLEN! ⚔", quest.brief.title.to_uppercase()), |s| bold(magenta(s)));
    rule();
}

pub fn won_again(clean: bool) {
    println!("\n  {}", bold(green("★ WON AGAIN ★")));
    let text = if clean {
        "This time you didn't need a hint. Now it counts as a win without one."
    } else {
        "You have won this quest before, so there is no new XP."
    };
    say(2, text, dim);
}

pub fn victory_words(quest: &Quest) {
    if !quest.brief.victory.is_empty() {
        println!();
        print_blocks(&quest.brief.victory, 2);
    }
}

pub fn bonuses(bonuses: &[(String, u32)]) {
    for (label, xp) in bonuses {
        println!("  {} {}", bold(cyan(label)), yellow(format!("+{xp} XP")));
    }
}

pub fn result(report: &Report) {
    let Verdict::Passed { output } = &report.verdict else { return };
    if let Some(tests) = report.tests {
        println!("  {}", green(format!("✔ {} passed", several(tests.passed, "test"))));
    } else if !output.trim().is_empty() {
        println!("\n  {}", dim("Program output:"));
        for line in output.trim().lines() {
            println!("  {} {line}", dim("│"));
        }
    }
    super::advice(&report.warnings());
}

pub fn award(award: &Award) {
    println!("\n  {} {}  {}", bold(yellow("🏆 TROPHY")), bold(&award.name), yellow(format!("+{} XP", award.xp)));
    say(5, &award.about, dim);
}

pub fn torch() {
    println!("\n  {}", bold(yellow("🔦 You found a torch")));
    say(5, "If you miss a day, the torch saves your streak.", dim);
}

pub fn streak(day: &Day, save: &Save) {
    let text = match day {
        Day::Next => format!("🔥 {} days in a row.", save.streak),
        Day::SavedByTorch => format!("🔦 You missed a day, but a torch saved your streak: {} days.", save.streak),
        Day::Same | Day::Fresh => return,
    };
    say(2, &text, yellow);
}

pub fn rank_up(index: usize) {
    println!();
    rule();
    println!("  {}", bold(magenta("▲ ▲ ▲   RANK UP   ▲ ▲ ▲")));
    shine("  You are now: ", RANKS[index].name, |s| bold(cyan(s)));
    if let Some(next) = RANKS.get(index + 1) {
        println!("  {}", dim(format!("Next: {} at {} XP", next.name, next.xp)));
    }
    rule();
}

pub fn region_cleared(world: &World, save: &Save, region: &Region) {
    println!("\n  {} {}", bold(green("✔ REGION CLEARED:")), bold(&region.name));
    println!("  {}", hud::progress_bar(world, save));
    if let Some(next) = world.region_after(region) {
        println!("  {} {}", dim("Next:"), bold(&next.name));
        say(2, &next.topic, dim);
    }
}

pub fn the_end() {
    art(lines::CRAB, |s| bold(magenta(s)));
    println!("  {}\n", bold(magenta("🎉 EVERY QUEST COMPLETE 🎉")));
}

pub fn what_next() {
    println!();
    say(2, lines::WHAT_NEXT, as_is);
    println!();
}

pub fn goodbye(quests: usize, xp: u32, save: &Save) {
    println!();
    if xp > 0 {
        println!("  {} {}, {}", bold("This session:"), several(quests, "quest"), yellow(format!("+{xp} XP")));
    }
    if save.streak > 1 {
        let when = if save.day == today() { "tomorrow" } else { "today" };
        say(2, &format!("🔥 {} days in a row. Win one quest {when} to keep your streak.", save.streak), yellow);
    }
    println!("\n  🦀 Saved. {} to continue.\n", bold("cargo run"));
}

pub fn better_order() {
    println!("\n  {}", bold(cyan("⬆ A BETTER ORDER")));
    say(2, lines::BETTER_ORDER, as_is);
    say(2, lines::START_AGAIN, dim);
}

pub fn improved_quests(quests: &[&Quest]) {
    println!("\n  {}", bold(cyan("⬆ QUESTS IMPROVED")));
    say(
        2,
        &format!(
            "There is a new version of {} that you haven't started. Your own work is safe.",
            several(quests.len(), "quest")
        ),
        dim,
    );
    for quest in quests.iter().take(LISTED) {
        println!("    {} {}", dim(format!("{:<8}", quest.code)), quest.brief.title);
    }
    if quests.len() > LISTED {
        println!("    {}", dim(format!("...and {} more", quests.len() - LISTED)));
    }
}

pub fn echoes_waiting(count: usize) {
    println!("\n  {}", bold(cyan("🔁 ECHOES FROM OLD QUESTS")));
    let waiting = several(count, "old quiz question");
    let text = format!("You have {waiting}. Each right answer gives you {ECHO_XP} XP and keeps your streak.");
    say(2, &text, as_is);
    say(2, "Press Enter to answer, or type **skip**.", dim);
}
