fn count_hits(rolls: &[u32]) -> u32 {
    let mut hits = 0;
    let record = |roll: u32| {
        if roll >= 10 {
            hits += 1;
        }
    };
    for &r in rolls {
        record(r);
    }
    hits
}

fn make_multiplier(factor: u32) -> impl Fn(u32) -> u32 {
    |x| x * factor
}

fn run_twice(f: impl Fn()) {
    f();
    f();
}

fn main() {
    println!("{}", count_hits(&[3, 12, 15, 9]));
    let triple = make_multiplier(3);
    println!("{}", triple(7));
}
