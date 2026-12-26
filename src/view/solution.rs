use super::hud;
use crate::diff::{self, Side};
use crate::files::{self, Solved};
use crate::lex::{Item, items};
use crate::player::Save;
use crate::ui::*;
use crate::world::{Block, Quest, World};
use std::fs;

const TESTS: &str = "mod tests";

pub fn solution(world: &World, save: &Save, quest: &Quest) {
    let files = files::solution(world, quest).unwrap_or_default();
    page(&[Shot::BIG], &|_| {
        hud::top(world, save, quest);
        for file in &files {
            compare(file, quest.package.is_some());
        }
        let skill = &quest.brief.settings.skill;
        say(2, &format!("**{}:** {}", skill.name, skill.sentence), as_is);
        let words: Vec<Block> =
            quest.brief.solution.iter().filter(|block| !matches!(block, Block::Code { .. })).cloned().collect();
        print_blocks(&words, 2);
        say(2, "Other solutions can be right, too.", soft);
    });
}

fn compare(file: &Solved, has_more_files: bool) {
    let yours = fs::read_to_string(files::exercises().join(&file.path)).unwrap_or_default().replace("\r\n", "\n");
    let (shipped, yours) = (items(&file.shipped), items(&yours));
    let find =
        |items: &[Item<'_>], name: &str| items.iter().find(|item| item.name == name).map(|item| item.text.to_string());
    if has_more_files {
        let name = file.path.rsplit_once("/src/").map_or(file.path.clone(), |(_, name)| format!("src/{name}"));
        out!("  {}", soft(end_of(&name, cols() - 3)));
    }
    let ours = items(&file.solved);
    let is_new = |item: &&Item| item.name != TESTS && find(&shipped, &item.name).as_deref() != Some(item.text);
    let changed: Vec<&Item> = ours.iter().filter(is_new).collect();
    let mine = |item: &Item| find(&yours, &item.name).unwrap_or_default();
    halves(
        || {
            heading("YOU");
            changed.iter().for_each(|item| code(&mine(item), item.text, Side::Old));
        },
        || {
            heading("OURS");
            changed.iter().for_each(|item| code(item.text, &find(&shipped, &item.name).unwrap_or_default(), Side::Old));
        },
    );
    out!();
}

fn code(text: &str, other: &str, marked: Side) {
    if text.is_empty() {
        out!("  {}\n", soft("(not there yet)"));
        return;
    }
    let sides = diff::lines(text, other).into_iter().filter(|(side, _)| *side != Side::New).map(|(side, _)| side);
    for (line, side) in highlight(text).iter().zip(sides) {
        let edge = if side == marked { good("+") } else { soft("│") };
        for line in fold(line, cols().saturating_sub(4)) {
            out!("  {edge} {line}");
        }
    }
    out!();
}
