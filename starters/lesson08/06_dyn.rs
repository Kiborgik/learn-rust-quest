mod creatures;

use creatures::{Cat, Creature, Frogs};

fn guests() -> Vec<Box<Cat>> {
    vec![Box::new(Cat), Box::new(Frogs { count: 10 }), Box::new(Cat)]
}

fn total_volume(guests: &[Box<dyn Creature>]) -> u32 {
    todo!()
}

fn random_guest(roll: u32) -> impl Creature {
    if roll % 2 == 0 { Cat } else { Frogs { count: roll } }
}

fn main() {
    for guest in &guests() {
        println!("Arriving: {}", guest.name());
    }
}
