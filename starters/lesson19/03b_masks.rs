use std::any::Any;

trait Voice {
    fn speak(&self) -> String;
}

trait Guest {
    fn mask(&self) -> &'static str {
        "an owl"
    }
}

struct Knight;

struct Dragon {
    gold: u32,
}

impl Voice for Knight {
    fn speak(&self) -> String {
        "Good evening.".to_string()
    }
}

impl Voice for Dragon {
    fn speak(&self) -> String {
        format!("Good evening. I only have {} coins. Honestly.", self.gold)
    }
}

impl Guest for Knight {}

impl Guest for Dragon {}

fn record(who: &dyn Voice) -> String {
    format!("\"{}\"", who.speak())
}

fn listen(guests: &[Box<dyn Guest>]) -> Vec<String> {
    guests.iter().map(|guest| record(guest)).collect()
}

fn find_dragon(guests: &[Box<dyn Guest>]) -> Option<&Dragon> {
    todo!()
}

fn main() {
    let guests: Vec<Box<dyn Guest>> = vec![Box::new(Knight), Box::new(Dragon { gold: 900 })];
    for (guest, words) in guests.iter().zip(listen(&guests)) {
        println!("{} says {words}", guest.mask());
    }
    println!("{}", find_dragon(&guests).is_some());
}
