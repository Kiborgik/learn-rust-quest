use std::cell::{Cell, RefCell};
use std::rc::Rc;

thread_local! {
    static ALIVE: Cell<u32> = const { Cell::new(0) };
}

struct Gear {
    name: &'static str,
    teeth: u32,
    parent: RefCell<Option<Rc<Gear>>>,
    twin: RefCell<Option<Rc<Gear>>>,
    children: RefCell<Vec<Rc<Gear>>>,
    on_tick: RefCell<Option<Box<dyn Fn() -> u32>>>,
}

impl Gear {
    fn new(name: &'static str, teeth: u32) -> Rc<Gear> {
        ALIVE.set(ALIVE.get() + 1);
        Rc::new(Gear {
            name,
            teeth,
            parent: RefCell::new(None),
            twin: RefCell::new(None),
            children: RefCell::new(Vec::new()),
            on_tick: RefCell::new(None),
        })
    }
}

impl Drop for Gear {
    fn drop(&mut self) {
        ALIVE.set(ALIVE.get() - 1);
    }
}

fn attach(parent: &Rc<Gear>, child: &Rc<Gear>) {
    *child.parent.borrow_mut() = Some(Rc::clone(parent));
    parent.children.borrow_mut().push(Rc::clone(child));
}

fn pair(left: &Rc<Gear>, right: &Rc<Gear>) {
    *left.twin.borrow_mut() = Some(Rc::clone(right));
    *right.twin.borrow_mut() = Some(Rc::clone(left));
}

fn wind_up(gear: &Rc<Gear>) {
    let me = Rc::clone(gear);
    *gear.on_tick.borrow_mut() = Some(Box::new(move || me.teeth * 2));
}

fn path_to_core(gear: &Rc<Gear>) -> Vec<&'static str> {
    let mut names = vec![gear.name];
    let mut next = gear.parent.borrow().clone();
    while let Some(gear) = next {
        names.push(gear.name);
        next = gear.parent.borrow().clone();
    }
    names
}

fn twin_name(gear: &Rc<Gear>) -> Option<&'static str> {
    gear.twin.borrow().as_ref().map(|twin| twin.name)
}

fn tick(gear: &Gear) -> u32 {
    gear.on_tick.borrow().as_ref().map_or(0, |wind| wind())
}

fn titan() -> Rc<Gear> {
    let core = Gear::new("core", 40);
    for (name, teeth) in [("left arm", 12), ("right arm", 12), ("left leg", 16), ("right leg", 16)] {
        let limb = Gear::new(name, teeth);
        attach(&limb, &Gear::new("pin", 4));
        attach(&core, &limb);
    }
    pair(&core.children.borrow()[0], &core.children.borrow()[1]);
    pair(&core.children.borrow()[2], &core.children.borrow()[3]);
    let heart = Gear::new("heart", 30);
    wind_up(&heart);
    attach(&core, &heart);
    core
}

fn main() {
    let core = titan();
    println!("The Titan has {} gears.", ALIVE.get());
    drop(core);
    println!("Now it is gone, and {} gears are still turning.", ALIVE.get());
}
