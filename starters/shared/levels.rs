use dungeon::game::Game;
use dungeon::map::{Map, SIGNS};
use dungeon::monsters::{Kind, Monster};
use dungeon::things::Thing;

const THINGS: [Thing; 4] = [Thing::Gold(10), Thing::Potion, Thing::Key, Thing::Crown];

pub fn level(picture: &str) -> Game {
    let (mut hero, mut monsters, mut things, mut plan) = ((0, 0), Vec::new(), Vec::new(), String::new());
    for (y, row) in (0..).zip(picture.trim().lines()) {
        for (x, sign) in (0..).zip(row.chars()) {
            if sign == '@' {
                hero = (x, y);
            }
            let kind = Kind::ALL.into_iter().find(|kind| kind.stats().sign == sign);
            monsters.extend(kind.map(|kind| Monster::new(kind, (x, y))));
            let thing = THINGS.into_iter().find(|thing| thing.sign() == sign);
            things.extend(thing.map(|thing| ((x, y), thing)));
            plan.push(if SIGNS.iter().any(|(known, _)| *known == sign) { sign } else { '.' });
        }
        plan.push('\n');
    }
    Game { monsters, things, ..Game::new(Map::parse(&plan).expect("Map::parse should read this map"), hero) }
}
