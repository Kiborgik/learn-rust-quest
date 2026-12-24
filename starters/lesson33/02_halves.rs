mod runes;
mod tally;

use runes::Rune;

fn find(sorted: &[Rune], wanted: Rune) -> Option<usize> {
    sorted.iter().position(|rune| *rune == wanted)
}

fn main() {
    let sorted: Vec<Rune> = (0..100_000).map(|n| Rune(n * 3)).collect();
    let (place, looks) = tally::count(|| find(&sorted, Rune(270_000)));
    println!("{place:?} after {looks} looks");
}
