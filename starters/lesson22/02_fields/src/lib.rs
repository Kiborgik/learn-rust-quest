pub mod capture;

use tracing::info;

pub struct Hero {
    pub name: String,
    pub hp: u32,
}

pub fn take_damage(hero: &mut Hero, damage: u32) {
    hero.hp = hero.hp.saturating_sub(damage);
    info!("{} took {} damage, hp now {}", hero.name, damage, hero.hp);
}
