#[cfg(test)]
mod scales;
#[cfg(test)]
mod tally;

use std::collections::HashMap;

fn longest(text: &str) -> String {
    let mut best = String::new();
    for word in text.split(' ') {
        let word = word.to_string();
        if word.len() > best.len() {
            best = word;
        }
    }
    best
}

fn count_words(text: &str) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for word in text.split(' ') {
        *counts.entry(word.to_string()).or_insert(0) += 1;
    }
    counts
}

fn main() {
    println!("{} {:?}", longest("a tiny dragon"), count_words("a a"));
}
