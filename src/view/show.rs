use super::moments::Show;
use crate::scene::{Blow, Duel, Fighter, Meter, Story, words_in_ticks};
use crate::ui::*;
use crate::world::{Beast, World};

const ROOM: usize = 48;
const WORD: usize = 14;
const MOODS: &[&str] = &["calm", "happy", "worried", "hurt", "proud", "asleep"];

pub fn story(world: &World, code: &str, message: &str, room: usize) -> Option<Story> {
    let words: Vec<String> = words_in_ticks(message).iter().map(|word| cut(word, WORD)).collect();
    Story::read(world.films.get(code)?, &words, room.min(ROOM))
}

fn fighter(name: &str, mini: String, drawing: Vec<String>, role: Role) -> Fighter {
    let meter = Meter { before: 2, left: 1, total: 2, label: String::new() };
    Fighter { name: name.to_string(), mini, drawing, meter, role }
}

fn duel(world: &World, beast: &Beast, hat: &str, mood: &str, blow: Blow, shout: &str) -> Box<dyn Film> {
    let art = &world.art;
    let crab = fighter("You", "🦀".into(), art.crab(&art.look(1_300, hat), mood, 0), Role::You);
    let foe = fighter(&beast.name, beast.face.mini(), art.monster(&beast.face), Role::Foe);
    Box::new(Duel::new(crab, foe, blow, shout, ROOM, Size::Big))
}

pub fn show(world: &World, name: &str) -> Option<Show> {
    let films: Vec<Box<dyn Film>> = match world.beast(name) {
        Some(beast) => {
            let stand = duel(world, beast, "", "calm", Blow::Arrives, "");
            let story = story(world, name, "", ROOM).map(|story| Box::new(story) as Box<dyn Film>);
            let hit = duel(world, beast, "", "happy", Blow::Hit, "⚔ HIT!");
            [Some(stand), story, Some(hit)].into_iter().flatten().collect()
        }
        None if !world.art.hat(name).is_empty() => {
            MOODS.iter().map(|mood| duel(world, &world.beasts[0], name, mood, Blow::Arrives, mood)).collect()
        }
        None => return None,
    };
    let film = Sequence(films);
    let stage = page(&[Shot::BIG], &|shot| {
        rule_with(&bold(gold(name)), "");
        stage(&film, shot);
        rule();
    });
    Some(Show { stage, film: Box::new(film), tune: "" })
}
