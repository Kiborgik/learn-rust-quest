fn largest<T>(items: &[T]) -> T {
    let mut best = items[0];
    for &x in items {
        if x > best {
            best = x;
        }
    }
    best
}

struct Chest {
    item: String,
}

impl Chest {
    fn new(item: String) -> Self {
        Chest { item }
    }
    fn open(self) -> String {
        self.item
    }
}

fn main() {
    println!("{}", largest(&[3, 9, 2]));
    println!("{}", Chest::new(String::from("gem")).open());
}
