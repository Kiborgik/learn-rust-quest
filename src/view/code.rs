use super::moments::Show;
use crate::player::Save;
use crate::scene::Puzzle;
use crate::ui::*;
use crate::world::{Block, Region, World};
use crate::{files, lex};
use std::fs;

const ROOM: usize = 72;

fn aligned(item: &str) -> String {
    let indent = item.len() - item.trim_start().len();
    let line = |line: &str| line.get(indent..).unwrap_or_default().to_string();
    item.lines().map(line).collect::<Vec<_>>().join("\n")
}

pub fn code(world: &World, save: &Save, region: &Region) -> Option<Show> {
    let sample = world.samples.get(&region.folder)?;
    let path = files::repo().join(&sample.file);
    let source = fs::read_to_string(&path).ok()?.replace("\r\n", "\n");
    let items: Vec<&str> = sample.items.iter().map(|item| lex::find(&source, item)).collect::<Option<_>>()?;
    let line = source.split(items.first()?).next()?.lines().count() + 1;
    let body = items.iter().map(|item| aligned(item)).collect::<Vec<_>>().join("\n\n");
    let film = |room: usize| Puzzle { rows: in_rows(&body, room.min(ROOM)) };
    let stage = page(&[Shot::BIG, Shot::SMALL], &|shot| {
        let is_big = shot.size == Size::Big && !plain();
        rule_with(&bold(gold("REAL CODE")), &soft(&region.name));
        let about = || {
            if is_big {
                let art = &world.art;
                art.crab(&art.look(save.xp, &save.hat), "proud", 0).iter().for_each(|row| out!("  {}", bold(you(row))));
                out!();
            }
            say(2, "This is a piece of Rust Quest itself, and you can read it now.", soft);
            out!();
            say(2, &sample.about, as_is);
            out!();
            let place = format!("{}:{line}", sample.file);
            out!("  {} {}\n", soft("▸"), file_link(&path, link(end_of(&place, cols() - 5))));
            if let Some((new, old)) = &sample.change {
                heading("TRY IT");
                say(2, &format!("Write `{new}` instead of `{old}`, and start the game again."), as_is);
            } else {
                heading("LOOK CLOSER");
            }
            say(2, &sample.then, as_is);
            if sample.change.is_some() {
                say(2, "Undo it in your editor when you have seen enough.", soft);
            }
        };
        pair(about, || {
            if is_big {
                stage(&film(cols()), shot);
            } else {
                print_blocks(&[Block::Code { tag: "rust".into(), body: body.clone() }], 0);
            }
        });
    });
    Some(Show { stage, film: Box::new(film(stage.map_or(ROOM, |stage| stage.room))), tune: "" })
}
