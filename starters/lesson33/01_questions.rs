mod runes;
mod tally;

use runes::Rune;

fn has_twins(runes: &[Rune]) -> bool {
    for (i, a) in runes.iter().enumerate() {
        for b in &runes[i + 1..] {
            if a == b {
                return true;
            }
        }
    }
    false
}

fn in_both(left: &[Rune], right: &[Rune]) -> Vec<Rune> {
    left.iter().copied().filter(|rune| right.contains(rune)).collect()
}

fn main() {
    let runes: Vec<Rune> = (0..2000).map(Rune).collect();
    let (twins, looks) = tally::count(|| has_twins(&runes));
    println!("twins: {twins}, after {looks} looks");
}
