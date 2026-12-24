#[derive(Debug, Clone, PartialEq)]
enum Head {
    Biter { teeth: u32 },
    Spitter(u32),
    Sleeper,
}

#[derive(Debug, PartialEq)]
enum Weapon {
    Sword,
    Torch,
    Bell,
}

fn damage(head: &Head) -> u32 {
    match head {
        Head::Biter { teeth } => teeth / 4,
        Head::Spitter(poison) => poison * 2,
        Head::Sleeper => 0,
    }
}

fn weakness(head: &Head) -> Weapon {
    match head {
        Head::Biter { .. } => Weapon::Sword,
        Head::Spitter(_) => Weapon::Torch,
        Head::Sleeper => Weapon::Bell,
    }
}

fn warning(head: &Head) -> String {
    match head {
        Head::Biter { teeth } => format!("It shows {teeth} teeth."),
        Head::Spitter(_) => String::from("Something drips."),
        Head::Sleeper => String::from("It snores."),
    }
}

fn after_a_cut(head: Head) -> Option<Head> {
    match head {
        Head::Biter { teeth } if teeth > 20 => Some(Head::Biter { teeth: teeth / 2 }),
        Head::Biter { .. } => None,
        Head::Spitter(_) => Some(Head::Sleeper),
        Head::Sleeper => None,
    }
}

fn main() {
    for head in [Head::Biter { teeth: 40 }, Head::Spitter(6), Head::Sleeper] {
        println!("{} It does {} damage.", warning(&head), damage(&head));
        println!("Use a {:?}. Next: {:?}", weakness(&head), after_a_cut(head));
    }
}
