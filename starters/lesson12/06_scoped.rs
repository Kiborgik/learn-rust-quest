use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;

fn parallel_sum(data: &[u64]) -> u64 {
    let mid = data.len() / 2;
    let left = thread::spawn(|| data[..mid].iter().sum::<u64>());
    let right = thread::spawn(|| data[mid..].iter().sum::<u64>());
    left.join().unwrap() + right.join().unwrap()
}

fn count_big(data: &[u32], chunk_size: usize) -> u32 {
    let counter = AtomicU32::new(0);
    counter.load(Ordering::Relaxed)
}

fn main() {
    let data: Vec<u64> = (1..=100).collect();
    println!("{}", parallel_sum(&data));
}
