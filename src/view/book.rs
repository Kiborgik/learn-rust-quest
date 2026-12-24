use crate::check;
use crate::player::Save;
use crate::ui::*;
use crate::world::{World, blocks};

pub fn bestiary(world: &World, save: &Save) {
    println!("  {}\n", bold("🐾 BESTIARY"));
    let mut hidden = 0;
    for beast in &world.beasts {
        let Some(met) = save.beasts.get(&beast.code) else {
            hidden += 1;
            continue;
        };
        println!("  {} {}  {}", bold(cyan(&beast.code)), bold(&beast.name), dim(format!("met {met}×")));
        say(8, &format!("{} {}", beast.meaning, beast.remedy), as_is);
    }
    if hidden > 0 {
        say(2, &format!("There are {hidden} more. You meet them when your code doesn't compile."), dim);
    }
}

pub fn explain(codes: &[&str]) {
    if codes.is_empty() {
        return say(2, "There is no error code to explain right now.", dim);
    }
    for code in codes {
        println!("\n  {}\n", bold(cyan(format!("{code}, explained by the compiler"))));
        match check::explain(code) {
            Some(text) => print_blocks(&blocks(&text), 2),
            None => say(2, "The compiler has no explanation for this error.", dim),
        }
    }
}
