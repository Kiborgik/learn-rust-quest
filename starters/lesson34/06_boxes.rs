#[derive(Debug, Clone, PartialEq)]
pub enum Monster {
    Slime { hp: u32 },
    Bat { hp: u32 },
    Dragon { hp: u32, scales: [u8; 1000] },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tile {
    pub x: u64,
    pub y: u64,
    pub height: u64,
    pub wet: u64,
}

pub fn dragon(hp: u32) -> Monster {
    Monster::Dragon { hp, scales: [7; 1000] }
}

fn main() {
    println!("a monster: {} bytes", size_of::<Monster>());
    println!("a tile: {} bytes", size_of::<Tile>());
}
