use crate::files;
use crate::player::{RANKS, Save, rank_index};
use crate::ui::*;
use crate::world::{Quest, Region, World};
use std::path::Path;

const BAR: usize = 20;

pub fn done(world: &World, save: &Save) -> u32 {
    world.quests().filter(|q| save.done.contains(&q.id)).count() as u32
}

pub fn progress_bar(world: &World, save: &Save) -> String {
    let (done, total) = (done(world, save), world.quests().count() as u32);
    format!("{} {}", bar(done, total, BAR), dim(format!("{done}/{total} quests")))
}

pub fn header(world: &World, save: &Save) {
    let index = rank_index(save.xp);
    let rank = &RANKS[index];
    let mut parts = vec![
        bold(cyan("🦀 RUST QUEST")),
        bold(rank.name),
        yellow(format!("{} XP", save.xp)),
        dim(format!("{}/{}", done(world, save), world.quests().count())),
    ];
    let extras = [("🔥", save.streak, 2), ("🔦", save.torches, 1)];
    parts.extend(extras.iter().filter(|(_, n, least)| n >= least).map(|(icon, n, _)| yellow(format!("{icon}{n}"))));
    println!();
    flow(2, &parts, " · ");
    match RANKS.get(index + 1) {
        Some(next) => println!(
            "  {} {}",
            bar(save.xp - rank.xp, next.xp - rank.xp, BAR),
            dim(format!("{} XP to {}", next.xp - save.xp, next.name))
        ),
        None => println!("  {}", bold(yellow("★ TOP RANK ★"))),
    }
    rule();
}

pub fn pips(region: &Region, save: &Save, current: &str) -> String {
    let pip = |quest: &Quest| {
        let state = if save.done.contains(&quest.id) { 0 } else { 2 - usize::from(quest.id == current) };
        let (fancy, ascii) = if quest.boss { ("◆◆◇", "#>B") } else { ("●◉○", "#>-") };
        let pick = |set: &str| set.chars().nth(state).unwrap_or_default().to_string();
        if plain() {
            return pick(ascii);
        }
        let todo: Style = if quest.boss { red } else { dim };
        [green, yellow, todo][state](pick(fancy))
    };
    region.quests.iter().map(pip).collect()
}

fn place(world: &World, save: &Save, quest: &Quest) {
    let region = world.region_of(quest);
    let label = if quest.boss { bold(red("👹 BOSS")) } else { bold(cyan(format!("Quest {}", quest.code))) };
    println!("  {} {}  {}", dim(format!("{} ·", region.number)), region.name, pips(region, save, &quest.id));
    println!("\n  {label}  {}  {}", bold(&quest.brief.title), yellow(format!("⭐{} XP", quest.xp)));
}

fn link(folder: &Path, path: &str, style: Style) -> String {
    let full = folder.join(path);
    file_link(&full, style(files::short(&full)))
}

pub fn notes_link(region: &Region) -> String {
    link(&files::starters(), &region.notes(), dim)
}

fn open_file(quest: &Quest) {
    println!("  📜 {}", link(&files::exercises(), &quest.open, |s| bold(blue(s))));
}

pub fn brief(world: &World, save: &Save, quest: &Quest) {
    place(world, save, quest);
    say(2, &quest.brief.story, dim);
    if !quest.brief.lesson.is_empty() {
        println!();
        print_blocks(&quest.brief.lesson, 2);
    }
    println!("\n  {}\n", bold(yellow("🎯 YOUR TASK")));
    print_blocks(&quest.brief.task, 2);
    println!();
    open_file(quest);
    improved(world, quest);
    rule();
}

pub fn card(world: &World, save: &Save, quest: &Quest, hints: usize) {
    place(world, save, quest);
    open_file(quest);
    println!("  📖 {}", link(&files::exercises(), &format!("{}.md", quest.stem), dim));
    improved(world, quest);
    for number in 1..=hints {
        hint(quest, number);
    }
    rule();
}

pub fn hint(quest: &Quest, number: usize) {
    if let Some(blocks) = quest.brief.hints.get(number.wrapping_sub(1)) {
        println!("\n  {}", yellow(format!("💡 Hint {number} of {}", quest.brief.hints.len())));
        print_blocks(blocks, 5);
    }
}

pub fn solution(quest: &Quest) {
    println!("\n  {}", bold(yellow("🗝 OUR SOLUTION")));
    say(2, "Lines with `-` are removed, and lines with `+` are new. Other solutions can be right, too.", dim);
    println!();
    print_blocks(&quest.brief.solution, 2);
}

fn improved(world: &World, quest: &Quest) {
    if files::has_update(world, quest) {
        println!();
        say(
            2,
            "⬆ There is a new version of this quest. Type **restore** to get it. Your own version is saved first.",
            cyan,
        );
    }
}
