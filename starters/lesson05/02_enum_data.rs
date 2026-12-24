enum Spell {
    Fireball(u32),
    Heal { amount: u32 },
    Shield,
    Teleport { x: i32, y: i32 },
}

impl Spell {
    fn mana_cost(&self) -> u32 {
        todo!()
    }
}

fn starter_spells() -> [Spell; 3] {
    [Spell::Fireball(40), Spell::Heal(20), Spell::Shield]
}

fn main() {
    let mut total = 0;
    for s in starter_spells() {
        total += s.mana_cost();
    }
    println!("Starter spells cost {total} mana");
}
