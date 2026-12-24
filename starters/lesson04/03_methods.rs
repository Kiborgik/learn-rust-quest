struct Potion {
    name: String,
    doses: u32,
}

impl Potion {
    fn is_empty(self) -> bool {
        self.doses == 0
    }

    fn drink(&self) -> bool {
        if self.doses == 0 {
            return false;
        }
        self.doses -= 1;
        true
    }

    fn pour_out(self) -> String {
        self.name
    }
}

fn main() {
    let mut p = Potion { name: String::from("Healing Potion"), doses: 2 };
    p.drink();
    println!("{}", p.label());
}
