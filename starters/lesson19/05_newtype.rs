use std::fmt;
use std::ops::Deref;

struct Item {
    name: String,
    qty: u32,
}

impl fmt::Display for Vec<Item> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let parts: Vec<String> = self.iter().map(|i| format!("{} x{}", i.name, i.qty)).collect();
        write!(f, "[{}]", parts.join(", "))
    }
}

fn main() {
    let inv = vec![Item { name: "rope".into(), qty: 2 }];
    println!("{inv}");
}
