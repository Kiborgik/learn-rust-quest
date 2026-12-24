use std::fmt::Debug;
use std::ops::Add;

#[derive(Debug)]
struct Slime {
    hp: u32,
}

#[derive(Debug)]
struct Dragon {
    name: String,
}

#[derive(Debug, PartialEq)]
struct Hoard(Vec<String>);

trait Monster {
    fn drop_loot(&self) -> Self::Loot;

    fn threat(&self) -> String {
        format!("{self:?}: danger {}", Self::DANGER)
    }
}

impl Monster for Slime {
    fn drop_loot(&self) -> u32 {
        self.hp / 10
    }
}

impl Monster for Dragon {
    fn drop_loot(&self) -> Hoard {
        Hoard(vec![format!("{}'s scale", self.name), String::from("gold")])
    }
}

impl Add for Hoard {
    fn add(self, other: Hoard) -> Hoard {
        Hoard(self.0.into_iter().chain(other.0).collect())
    }
}

trait Hunt {
    fn hunt(self) -> String;
}

impl Hunt for Iterator {
    fn hunt(self) -> String {
        self.map(|monster| monster.threat()).collect::<Vec<_>>().join(", ")
    }
}

fn total_danger(monsters: &[M]) -> u32 {
    M::DANGER * monsters.len() as u32
}

fn richest(monsters: &[M]) -> Option<&M> {
    monsters.iter().max_by_key(|monster| monster.drop_loot())
}

fn main() {
    let slimes = [Slime { hp: 55 }, Slime { hp: 12 }];
    println!("{}", slimes.iter().hunt());
    println!("{} {:?}", total_danger(&slimes), richest(&slimes).map(|slime| slime.hp));
}
