#[derive(Debug, Clone, PartialEq)]
enum Effect {
    Damage { kind: &'static str, power: u32 },
    Heal { who: &'static str, power: u32 },
    Shield(Vec<&'static str>),
    Many(Vec<Effect>),
    Nothing,
}

macro_rules! spell {
    (fire $power:literal) => {
        Effect::Damage { kind: "fire", power: $power }
    };
}

fn pages(level: u32) -> Vec<Effect> {
    vec![
        spell!(fire 12),
        spell!(ice 5 + 2),
        spell!(heal Ferris by 20),
        spell!(heal Lumi by level * 2),
        spell!(shield Ferris),
        spell!(shield Ferris, Lumi, Corro,),
        spell!(3 times { ice 1 }),
        spell!(all [fire 1] [heal Lumi by 3] [2 times { ice 4 }]),
        spell!(fire 10, if level > 5),
    ]
}

fn main() {
    for effect in pages(7) {
        println!("{effect:?}");
    }
}
