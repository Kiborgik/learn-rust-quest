mod gold;

pub use gold::Gold;

pub trait GoldExt {
    fn gold(self) -> Gold;
}

pub trait TotalGold: Iterator<Item = Gold> + Sized {}

pub struct Monster {
    pub name: &'static str,
    pub loot: Gold,
}

fn main() {
    println!("{}", Gold(5));
}
