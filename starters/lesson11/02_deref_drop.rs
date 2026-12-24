use std::ops::Deref;

struct Gear {
    name: String,
}

impl Gear {
    fn new(name: &str) -> Gear {
        println!("Gear {name} starts turning");
        Gear { name: name.to_string() }
    }
}

fn print_len(label: &str, s: &str) {
    println!("Gear {label} is {} letters long", s.len());
}

fn main() {
    let _a = Gear::new("Alpha");
    let b = Gear::new("Bronze");
    let _c = Gear::new("Copper");
    print_len("Bronze", &b);
    println!("Main loop done");
}
