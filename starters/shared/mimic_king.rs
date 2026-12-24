use crate::mimics::is_caught;

pub type Merge = fn(&[i32], &[i32]) -> Vec<i32>;

struct Mimic {
    clue: &'static str,
    merge: Merge,
}

pub fn honest(a: &[i32], b: &[i32]) -> Vec<i32> {
    let mut all = [a, b].concat();
    all.sort_unstable();
    all
}

fn changed(a: &[i32], b: &[i32], change: impl FnOnce(&mut Vec<i32>)) -> Vec<i32> {
    let mut all = honest(a, b);
    change(&mut all);
    all
}

const COURT: [Mimic; 12] = [
    Mimic { clue: "It doesn't sort.", merge: |a, b| [a, b].concat() },
    Mimic { clue: "If a number is there twice, it loses one.", merge: |a, b| changed(a, b, |all| all.dedup()) },
    Mimic {
        clue: "It loses the last number.",
        merge: |a, b| changed(a, b, |all| all.truncate(all.len().saturating_sub(1))),
    },
    Mimic { clue: "It sorts in the wrong direction.", merge: |a, b| changed(a, b, |all| all.reverse()) },
    Mimic {
        clue: "It has a problem with an empty list on the left.",
        merge: |a, b| if a.is_empty() { vec![] } else { honest(a, b) },
    },
    Mimic {
        clue: "It has a problem with an empty list on the right.",
        merge: |a, b| if b.is_empty() { vec![] } else { honest(a, b) },
    },
    Mimic { clue: "It stops after four numbers.", merge: |a, b| changed(a, b, |all| all.truncate(4)) },
    Mimic { clue: "It ignores the minus sign.", merge: |a, b| changed(a, b, |all| all.sort_by_key(|n| n.abs())) },
    Mimic { clue: "It loses the zero.", merge: |a, b| changed(a, b, |all| all.retain(|n| *n != 0)) },
    Mimic {
        clue: "It only works if both lists have the same length.",
        merge: |a, b| honest(&a[..a.len().min(b.len())], &b[..a.len().min(b.len())]),
    },
    Mimic { clue: "It thinks that the left list always has the smallest number.", merge: left_first },
    Mimic { clue: "It loses very big numbers.", merge: |a, b| changed(a, b, |all| all.retain(|n| *n < 1000)) },
];

fn left_first(a: &[i32], b: &[i32]) -> Vec<i32> {
    let start = a.first().copied().unwrap_or(i32::MIN);
    changed(a, b, |all| all.iter_mut().for_each(|n| *n = (*n).max(start)))
}

pub fn escaped(examine: fn(Merge)) -> u32 {
    if is_caught(|| examine(honest)) {
        println!("Your test failed for the right function. So all mimics got away.");
        return COURT.len() as u32;
    }
    let free: Vec<&Mimic> = COURT.iter().filter(|mimic| !is_caught(|| examine(mimic.merge))).collect();
    println!("{} mimics got away.", free.len());
    for mimic in free.iter().take(3) {
        println!("- {}", mimic.clue);
    }
    free.len() as u32
}
