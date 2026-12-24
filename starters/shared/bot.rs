use dungeon::dig::LAST;
use dungeon::game::Game;
use dungeon::map::{Place, Tile, WAYS, step};
use dungeon::play::{Command, Ending, play};
use std::collections::VecDeque;
use std::panic::{AssertUnwindSafe, catch_unwind};

const DUNGEONS: u64 = 20;
const PATIENCE: u32 = 3000;
const WEAK: i32 = 8;

#[derive(Default)]
struct Bot {
    turns: u32,
    trouble: Option<String>,
}

fn way_to(game: &Game, goal: impl Fn(Place) -> bool) -> Option<Place> {
    let (width, height) = game.map.size();
    let mut seen = vec![false; (width * height) as usize];
    let mut queue = VecDeque::from([(game.hero.place, None)]);
    while let Some((place, start)) = queue.pop_front() {
        for way in WAYS {
            let next = step(place, way);
            let closed = match game.map.tile(next) {
                Tile::Wall => true,
                Tile::Door => game.hero.keys == 0,
                Tile::Floor | Tile::Stairs => false,
            };
            if closed || std::mem::replace(&mut seen[(next.1 * width + next.0) as usize], true) {
                continue;
            }
            let start = start.or(Some(way));
            if goal(next) {
                return start;
            }
            queue.push_back((next, start));
        }
    }
    None
}

fn is_open(game: &Game, place: Place) -> bool {
    matches!(game.map.tile(place), Tile::Floor | Tile::Stairs)
}

impl Bot {
    fn next(&mut self, game: &Game) -> Command {
        self.turns += 1;
        self.plan(game).unwrap_or_else(|trouble| {
            self.trouble = Some(format!("level {}: {trouble}", game.depth));
            Command::Leave
        })
    }

    fn plan(&self, game: &Game) -> Result<Command, String> {
        let hero = &game.hero;
        let is_near = |way: &Place| game.monsters.iter().any(|monster| monster.place == step(hero.place, *way));
        let has_thing = |place: Place| game.things.iter().any(|(there, _)| *there == place);
        if self.turns > PATIENCE {
            return Err(format!("the game isn't over after {PATIENCE} turns"));
        }
        if hero.hp <= 0 {
            return Err("the hero is dead, but the game goes on".into());
        }
        if !is_open(game, hero.place) {
            return Err("the hero is stuck in a wall".into());
        }
        if let Some(monster) = game.monsters.iter().find(|monster| !is_open(game, monster.place)) {
            return Err(format!("a {} is stuck in a wall", monster.kind.stats().name));
        }
        if hero.hp <= WEAK && hero.potions > 0 {
            return Ok(Command::Drink);
        }
        let way = WAYS.into_iter().find(is_near).or_else(|| way_to(game, has_thing));
        let way = way.or_else(|| way_to(game, |place| game.map.tile(place) == Tile::Stairs));
        way.map(Command::Walk).ok_or_else(|| "there is no way to go on".into())
    }
}

pub fn broken_dungeons() -> u32 {
    let (mut broken, mut won) = (0, 0);
    for seed in 1..=DUNGEONS {
        let mut bot = Bot::default();
        let ending = catch_unwind(AssertUnwindSafe(|| play(seed, |game| bot.next(game))));
        let trouble = match (ending, bot.trouble) {
            (Err(_), _) => Some("it panicked".to_string()),
            (Ok(_), Some(trouble)) => Some(trouble),
            (Ok(Ending::Left), None) => Some("it ended without a reason".into()),
            (Ok(Ending::Dead { depth }), None) => (depth > LAST).then(|| format!("there is no level {depth}")),
            (Ok(Ending::Won { .. }), None) => {
                won += 1;
                None
            }
        };
        if let Some(trouble) = trouble {
            println!("Dungeon {seed}, {trouble}.");
            broken += 1;
        }
    }
    println!("The bot walked through {DUNGEONS} dungeons, {broken} are broken. It won {won} times.");
    if won == 0 && broken == 0 {
        println!("But the bot never wins. Use fewer monsters or more potions.");
        return 1;
    }
    broken
}
