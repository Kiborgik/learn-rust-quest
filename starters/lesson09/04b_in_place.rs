mod fish;

use fish::{Fish, catch};

fn throw_back(catch: &mut Vec<Fish>, smallest: u32) {
    for i in 0..catch.len() {
        if catch[i].weight < smallest {
            catch.remove(i);
        }
    }
}

fn for_the_king(catch: &mut Vec<Fish>) -> Vec<Fish> {
    todo!()
}

fn line_up(catch: &mut [Fish]) {
    todo!()
}

fn main() {
    let mut boat = catch();
    throw_back(&mut boat, 2);
    println!("{boat:?}");
}
