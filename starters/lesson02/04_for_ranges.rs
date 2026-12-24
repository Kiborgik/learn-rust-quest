fn crystals_up_to(n: u32) -> u32 {
    let mut total = 0;
    for i in 1..n {
        total += i;
    }
    total
}

fn sum_of_evens(n: u32) -> u32 {
    todo!()
}

fn highest_multiple(n: u32, k: u32) -> u32 {
    todo!()
}

fn total_weight(gems: [u32; 4]) -> u32 {
    todo!()
}

fn main() {
    println!("Crystals: {}", crystals_up_to(10));
    println!("Even crystals: {}", sum_of_evens(10));
    println!("Highest multiple of 7 below 50: {}", highest_multiple(50, 7));
    println!("Gem weight: {}", total_weight([3, 1, 4, 1]));
}
