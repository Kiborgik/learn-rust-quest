#[cfg(test)]
mod mimic_king;
#[cfg(test)]
mod mimics;

fn merge(a: &[i32], b: &[i32]) -> Vec<i32> {
    let mut all = [a, b].concat();
    all.sort();
    all
}

fn examine(merge: fn(&[i32], &[i32]) -> Vec<i32>) {
    assert_eq!(merge(&[2], &[]), [2]);
}

fn main() {
    examine(merge);
    println!("The honest chest passes.");
}
