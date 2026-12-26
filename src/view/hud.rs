use crate::files;
use crate::player::{RANKS, Save, rank_index};
use crate::ui::*;
use crate::world::{Quest, Region, World};
use std::path::Path;

const BAR: usize = 20;
const SHARE: usize = 8;

pub fn done(world: &World, save: &Save) -> u32 {
    world.quests().filter(|q| save.done.contains(&q.id)).count() as u32
}

pub fn progress_bar(world: &World, save: &Save) -> String {
    let (done, total) = (done(world, save), world.quests().count() as u32);
    format!("{} {}", bar(done, total, BAR), soft(format!("{done}/{total} quests")))
}

pub fn top(world: &World, save: &Save, quest: &Quest) {
    let rank = &RANKS[rank_index(save.xp)];
    let done = format!("{} · {}/{}", rank.name, done(world, save), world.quests().count());
    rule_with(&soft(&world.region_of(quest).name), &soft(done));
}

pub fn title(quest: &Quest, note: &str) {
    let label = if quest.boss { bold(foe("BOSS")) } else { bold(you(&quest.code)) };
    heading_with(&format!("{label}  {}", bold(&quest.brief.title)), &soft(note));
}

pub fn path(region: &Region, save: &Save, here: &str) -> String {
    let step = |quest: &Quest| {
        let is_done = save.done.contains(&quest.id);
        let signs = if plain() { ["#", ">", "-", "#", ">", "B"] } else { ["●", "🦀", "○", "◆", "🦀", "◇"] };
        let state = if quest.id == here { 1 } else { 2 * usize::from(!is_done) };
        let shine: Style = if save.golden.contains(&quest.id) { gold } else { good };
        let style: Style = if is_done { shine } else { [good, you, soft][state] };
        let sign = if state == 0 && save.plus.contains(&quest.id) {
            "◉"
        } else {
            signs[state + 3 * usize::from(quest.boss)]
        };
        style(sign.to_string())
    };
    region.quests.iter().map(step).collect::<Vec<_>>().join(&soft(if plain() { "" } else { "─" }))
}

fn link(folder: &Path, path: &str, style: Style) -> String {
    let full = folder.join(path);
    file_link(&full, style(end_of(&files::short(&full), cols() - 5)))
}

pub fn notes_link(region: &Region) -> String {
    link(&files::starters(), &region.notes(), soft)
}

pub fn page_link(quest: &Quest) {
    out!("  {} {}", soft("▸"), link(&files::exercises(), &format!("{}.md", quest.stem), soft));
}

pub fn open_file(quest: &Quest) {
    out!("  {} {}", you("▸"), link(&files::exercises(), &quest.open, |s| bold(crate::ui::link(s))));
}

pub fn share(done: usize, total: usize) -> String {
    format!("{} {}", bar(done as u32, total as u32, SHARE), soft(format!("{done}/{total}")))
}

pub fn voice(line: &str) {
    if !line.is_empty() {
        say_after(2, if plain() { "" } else { "🦀 " }, as_is, &format!("\"{line}\""), soft);
    }
}

pub fn hint(quest: &Quest, number: usize) {
    if let Some(blocks) = quest.brief.hints.get(number.wrapping_sub(1)) {
        out!();
        heading(&format!("HINT {number} of {}", quest.brief.hints.len()));
        print_blocks(blocks, 2);
    }
}

pub fn improved(world: &World, quest: &Quest) {
    if files::has_update(world, quest) {
        out!();
        say(
            2,
            "⬆ There is a new version of this quest. Type **restore** to get it. Your own version is saved first.",
            you,
        );
    }
}
