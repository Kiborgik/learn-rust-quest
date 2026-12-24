struct Item {
    name: String,
    weight: u32,
}

impl Item {
    fn new(name: &str, weight: u32) -> Self {
        Self { name: name.to_string(), weight }
    }
}

struct Coord(i32, i32);

fn main() {
    let rope = Item::new("Rope", 2);
    println!("{:?}", rope);
    println!("{:#?}", rope);
    let here = Coord(1, 2);
    let there = here;
    println!("{:?} {:?}", here, there);
}
