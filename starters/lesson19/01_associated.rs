trait Container {
    type Item;
    fn get(&self, i: usize) -> Option<&Self::Item>;

    fn first(&self) -> Option<&Self::Item> {
        self.get(0)
    }
}

struct Backpack {
    items: Vec<String>,
}

struct Wallet {
    coins: [u32; 3],
}

impl Container for Backpack {
    fn get(&self, i: usize) -> Option<&String> {
        self.items.get(i)
    }
}

fn describe_first<C: Container<Item = String>>(c: &C) -> String {
    match c.first() {
        Some(s) => format!("first: {s}"),
        None => "empty".to_string(),
    }
}

fn main() {
    let bag = Backpack { items: vec!["rope".into(), "torch".into()] };
    println!("{}", describe_first(&bag));
}
