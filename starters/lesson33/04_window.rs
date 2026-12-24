fn best_days(gold: &[i64], days: usize) -> Option<i64> {
    gold.windows(days).map(|window| window.iter().sum()).max()
}

fn main() {
    println!("{:?}", best_days(&[3, -1, 8, 4, -9, 5], 3));
}
