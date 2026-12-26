use super::lines::several;
use super::moments::Show;
use crate::ansi::strip;
use crate::check::{self, Report};
use crate::player::Save;
use crate::ui::{self, *};
use crate::world::{Beast, World, blocks};

const NAME: usize = 28;
const FACTS: usize = 28;

pub fn bestiary(world: &World, save: &Save) {
    let met = |beast: &Beast| save.beasts.get(&beast.code).copied();
    let count = world.beasts.iter().filter(|beast| met(beast).is_some()).count();
    page(&[Shot::BIG], &|_| {
        rule_with(&bold(gold("MONSTER BOOK")), &soft(format!("{count}/{}", world.beasts.len())));
        spread(|| {
            for (beast, times) in world.beasts.iter().filter_map(|beast| Some((beast, met(beast)?))) {
                may_break();
                let room = NAME.min(cols() - FACTS);
                let name = fit(&bold(cut(&beast.name, room)), room);
                let line =
                    format!("  {} {name} {}", foe(beast.face.mini()), soft(format!("{:<8} met {times}×", beast.code)));
                out!("{}", cut(&line, cols()));
            }
        });
        out!();
        let hidden = world.beasts.len() - count;
        say(2, &format!("There are {hidden} more. You meet them when something goes wrong."), soft);
        say(2, "Look at one of them with its code, like `beasts E0382`.", soft);
    });
}

pub fn beast(world: &World, save: &Save, beast: &Beast) {
    let times = save.beasts.get(&beast.code).copied().unwrap_or(0);
    page(&[Shot::BIG], &|_| {
        rule_with(&bold(foe(&beast.name)), &soft(&beast.code));
        let picture = || {
            if !plain() {
                world.art.monster(&beast.face).iter().for_each(|row| out!("       {}", bold(foe(row))));
            }
            out!("\n  {}", soft(format!("met {}", several(times, "time"))));
        };
        let words = || {
            say(0, &beast.meaning, as_is);
            say(0, &format!("**Weakness:** {}", beast.remedy), as_is);
        };
        pair(picture, words);
    });
}

pub fn skins() {
    page(&[Shot::BIG], &|_| {
        rule();
        heading("SKINS");
        out!();
        for skin in ui::skins() {
            let mark = if skin.name == worn().name { bold(you("▸")) } else { " ".to_string() };
            out!("{}", cut(&format!("  {mark} {} {}", bold(format!("{:<9}", skin.name)), skin.sample()), cols()));
            say(4, &skin.about, soft);
        }
        out!();
        say(2, "Type **skin** and a name, like `skin amber`.", as_is);
    });
}

pub fn explain(world: &World, report: &Report) -> Option<Show> {
    let codes = report.codes();
    let texts: Vec<(&str, Option<String>)> = codes.iter().map(|code| (*code, check::explain(code))).collect();
    let film = || {
        let note = *report.errors().first()?;
        Some(Box::new(super::story(world, note.code(world), &strip(&note.text), cols())?) as Box<dyn Film>)
    };
    if codes.is_empty() {
        say(2, "There is no error code to explain right now.", soft);
        return None;
    }
    let stage = page(&[Shot::BIG, Shot::SMALL], &|shot| {
        for (place, (code, text)) in texts.iter().enumerate() {
            rule_with(&bold(foe(code)), &soft("explained by the compiler"));
            if let Some(film) = film().filter(|_| place == 0 && !plain() && shot.size == Size::Big) {
                stage(&*film, shot);
            }
            match text {
                Some(text) => spread(|| print_blocks(&blocks(text), 2)),
                None => say(2, "The compiler has no explanation for this error.", soft),
            }
        }
    });
    Some(Show { stage, film: film()?, tune: "" })
}
