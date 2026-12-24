pub const CURRENT_VERSION: u32 = 2;

#[derive(Debug, Clone, PartialEq)]
pub struct Hero {
    pub name: String,
    pub level: u32,
    pub hp: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Item {
    Weapon { name: String, damage: u32 },
    Potion { heals: u32 },
    Gold { amount: u32 },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Save {
    pub version: u32,
    pub hero: Hero,
    pub inventory: Vec<Item>,
    pub achievements: Vec<String>,
}

pub fn save(s: &Save) -> String {
    todo!()
}

pub fn load_json(text: &str) -> Result<Save, String> {
    todo!()
}

pub fn load_any(text: &str) -> Result<Save, String> {
    todo!()
}
