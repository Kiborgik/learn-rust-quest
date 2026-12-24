use std::slice;

pub fn split_at_mut(values: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    let len = values.len();
    assert!(mid <= len, "mid {mid} is past the end ({len})");
    (&mut values[..mid], &mut values[mid..])
}

pub fn first_two_mut(values: &mut [i32]) -> Option<(&mut i32, &mut i32)> {
    todo!()
}

fn main() {
    let mut hp = [10, 20, 30, 40];
    let (left, right) = split_at_mut(&mut hp, 2);
    left[0] += right[1];
    println!("{hp:?}");
}
