use std::cell::{Cell, RefCell};

struct Clockwork {
    turns: u32,
    log: Vec<String>,
}

impl Clockwork {
    fn new() -> Self {
        Clockwork { turns: 0, log: Vec::new() }
    }

    fn turn(&self, by: &str) {
        self.turns += 1;
        self.log.push(format!("turned by {by}"));
    }

    fn history_len(&self) -> usize {
        self.log.len()
    }

    fn report(&self) -> usize {
        let log = self.log.borrow();
        let summary = format!("{} entries", log.len());
        self.log.borrow_mut().push(summary);
        self.log.borrow().len()
    }
}

fn main() {
    let c = Clockwork::new();
    c.turn("Ferris");
    c.turn("Corro");
    println!("{} turns, {} log lines", c.turns.get(), c.history_len());
}
