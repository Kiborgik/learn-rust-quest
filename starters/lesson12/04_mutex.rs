use std::sync::Mutex;

struct Jar {
    honey: Mutex<u32>,
}

impl Jar {
    fn new(honey: u32) -> Self {
        Jar { honey: Mutex::new(honey) }
    }

    fn deposit(&self, amount: u32) {
        self.honey += amount;
    }

    fn withdraw(&self, amount: u32) -> bool {
        todo!()
    }

    fn royal_tax(&self) -> u32 {
        todo!()
    }

    fn amount(&self) -> u32 {
        *self.honey.lock().unwrap()
    }
}

fn main() {
    let jar = Jar::new(100);
    jar.deposit(50);
    println!("{}", jar.amount());
}
