mod archmage;

use archmage::{Duelist, Move, View, duel};

struct Brawler;

impl Duelist for Brawler {
    fn name(&self) -> String {
        String::from("Brawler")
    }

    fn next_move(&mut self, _view: &View) -> Move {
        Move::Strike
    }
}

fn champion() -> Box<dyn Duelist> {
    Box::new(Brawler)
}

fn main() {
    let mut champion = champion();
    let left = duel(champion.as_mut());
    println!("{} leaves the Archmage with {left} HP.", champion.name());
}
