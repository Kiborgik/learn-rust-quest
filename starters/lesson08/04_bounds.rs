mod creatures;

use creatures::{Cat, Creature, Frogs};
use std::fmt::Debug;
use std::fmt::Display;

fn banner<T>(value: T) -> String {
    format!("<<{value}>>")
}

fn twins<T>(value: T) -> (T, T) {
    (value.clone(), value)
}

fn report(c: &impl Creature) -> String {
    format!("{}: {}", c.name(), c.volume())
}

fn compare<A>(a: A, b: A) -> String
where
    A: Debug,
{
    format!("{:?} vs {:?}: {}", a, b, a == b)
}

fn loudest(a: &impl Creature, b: &impl Creature) -> String {
    todo!()
}

fn main() {
    println!("{}", banner(7));
    println!("{}", report(&Cat));
    println!("{}", report(&Frogs { count: 9 }));
}
