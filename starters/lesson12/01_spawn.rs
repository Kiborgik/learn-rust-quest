use std::thread;

fn parallel_square(n: u64) -> u64 {
    let handle = thread::spawn(move || n * n);
    handle
}

fn sum_on_workers(count: u64) -> u64 {
    todo!()
}

fn main() {
    println!("{}", parallel_square(12));
    println!("{}", sum_on_workers(4));
}
