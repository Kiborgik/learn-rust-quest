use std::cell::RefCell;
use std::rc::{Rc, Weak};

#[derive(Debug)]
struct Room {
    name: String,
    parent: RefCell<Option<Rc<Room>>>,
    children: RefCell<Vec<Rc<Room>>>,
}

impl Room {
    fn new(name: &str) -> Rc<Room> {
        Rc::new(Room { name: name.to_string(), parent: RefCell::new(None), children: RefCell::new(Vec::new()) })
    }
}

fn attach(parent: &Rc<Room>, child: &Rc<Room>) {
    *child.parent.borrow_mut() = Some(Rc::clone(parent));
    parent.children.borrow_mut().push(Rc::clone(child));
}

fn parent_name(room: &Rc<Room>) -> Option<String> {
    todo!()
}

fn main() {
    let tower = Room::new("Tower");
    let attic = Room::new("Attic");
    attach(&tower, &attic);
    println!("{:?}", parent_name(&attic));
}
