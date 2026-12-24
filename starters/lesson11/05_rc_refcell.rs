use std::cell::RefCell;
use std::rc::Rc;

type Stash = Vec<String>;

struct Hero {
    name: String,
    stash: Stash,
}

impl Hero {
    fn new(name: &str, stash: &Rc<RefCell<Stash>>) -> Hero {
        Hero { name: name.to_string(), stash: Rc::clone(stash) }
    }

    fn deposit(&self, item: &str) {
        todo!()
    }

    fn take(&self) -> Option<String> {
        todo!()
    }
}

fn total_items(stash: &Rc<RefCell<Stash>>) -> usize {
    todo!()
}

fn main() {
    let shared = Rc::new(RefCell::new(Vec::new()));
    let ferris = Hero::new("Ferris", &shared);
    let corro = Hero::new("Corro", &shared);
    ferris.deposit("gear");
    corro.deposit("spring");
    println!("{} took {:?}", ferris.name, ferris.take());
    println!("{} items left", total_items(&shared));
}
