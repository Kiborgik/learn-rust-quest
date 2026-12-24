use std::rc::Rc;

#[derive(Debug)]
struct Blueprint {
    floors: u32,
}

struct Party {
    name: String,
    plan: Blueprint,
}

fn assemble() -> (Rc<Blueprint>, Vec<Party>) {
    let plan = Rc::new(Blueprint { floors: 13 });
    let parties = vec![
        Party { name: String::from("Red"), plan: plan },
        Party { name: String::from("Blue"), plan: plan },
        Party { name: String::from("Gold"), plan: plan },
    ];
    (plan, parties)
}

fn owners(plan: &Rc<Blueprint>) -> usize {
    todo!()
}

fn main() {
    let (plan, parties) = assemble();
    println!("{} owners", owners(&plan));
    for p in &parties {
        println!("{} sees {} floors", p.name, p.plan.floors);
    }
}
