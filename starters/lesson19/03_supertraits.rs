use std::fmt;

trait Named {
    fn name(&self) -> String;
}

trait Champion {
    fn victories(&self) -> u32;

    fn boast(&self) -> String {
        format!("I am {}, {self}, with {} victories!", self.name(), self.victories())
    }
}

struct Knight {
    name: String,
    wins: u32,
}

impl Named for Knight {
    fn name(&self) -> String {
        self.name.clone()
    }
}

impl Champion for Knight {
    fn victories(&self) -> u32 {
        self.wins
    }
}

fn main() {
    let k = Knight { name: "Ferris".into(), wins: 12 };
    println!("{}", k.boast());
}
