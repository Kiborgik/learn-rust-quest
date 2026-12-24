pub trait Creature {
    fn name(&self) -> String;
    fn volume(&self) -> u32;
}

pub struct Cat;

pub struct Frogs {
    pub count: u32,
}

impl Creature for Cat {
    fn name(&self) -> String {
        "a cat".to_string()
    }

    fn volume(&self) -> u32 {
        20
    }
}

impl Creature for Frogs {
    fn name(&self) -> String {
        format!("{} frogs", self.count)
    }

    fn volume(&self) -> u32 {
        self.count * 5
    }
}
