fn first_two(items: &[u32]) -> (Option<&u32>, Option<&u32>) {
    let mut it = items.iter();
    todo!()
}

fn total(items: &[u32]) -> u32 {
    let sum = items.iter().sum();
    sum.min(9999)
}

fn boost_all(stats: &mut [u32]) {
    stats.iter().map(|s| s + 10);
}

fn into_names(party: Vec<(String, u32)>) -> Vec<String> {
    todo!()
}

fn main() {
    println!("{:?}", first_two(&[7, 8, 9]));
    println!("{}", total(&[1, 2, 3]));
}
