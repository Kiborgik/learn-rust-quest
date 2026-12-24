mod costs;

use std::fmt;

#[derive(Debug, PartialEq)]
enum CastError {
    NotEnoughMana { needed: u32, have: u32 },
    UnknownSpell(String),
    Silenced,
}

fn cast(spell: &str, mana: u32, silenced: bool) -> Result<u32, CastError> {
    if silenced {
        return Err(CastError::Silenced);
    }
    let Some(cost) = costs::cost_of(spell) else {
        return Err(CastError::UnknownSpell(spell.to_string()));
    };
    Ok(mana - cost)
}

fn main() {
    match cast("fireball", 12, false) {
        Ok(left) => println!("Cast! {left} mana left"),
        Err(e) => println!("Failed: {e}"),
    }
}
