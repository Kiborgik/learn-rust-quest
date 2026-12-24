use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

fn first_duplicate(relics: &[&str]) -> Option<String> {
    let mut seen = HashSet::new();
    for r in relics {
        if seen.insert(*r) {
            return Some(r.to_string());
        }
    }
    None
}

fn report(relics: &[&str]) -> String {
    let mut counts = HashMap::new();
    for r in relics {
        *counts.entry(*r).or_insert(0) += 1;
    }
    let mut parts = Vec::new();
    for (name, n) in &counts {
        parts.push(format!("{name}={n}"));
    }
    parts.join(", ")
}

fn unique_sorted(values: &[u32]) -> Vec<u32> {
    todo!()
}

fn main() {
    let relics = ["ring", "amulet", "ring", "crown", "amulet", "ring"];
    println!("{:?}", first_duplicate(&relics));
    println!("{}", report(&relics));
    println!("{:?}", unique_sorted(&[5, 1, 5, 3, 1]));
}
