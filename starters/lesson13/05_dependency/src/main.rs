use rand::{Rng, RngExt};

fn roll(rng: &mut impl Rng, sides: u32) -> u32 {
    rng.random_range(1..sides)
}

fn main() {
    let mut rng = rand::rng();
    let rolls: Vec<u32> = (0..5).map(|_| roll(&mut rng, 6)).collect();
    println!("You rolled {rolls:?}");
}
