fn total(weights: &[u32]) -> u32 {
    let mut sum = 0;
    for w in weights {
        sum += w;
    }
    sum
}

fn repair_all(durability: &mut [u32]) {
    for d in durability {
        d += 10;
    }
}

fn duplicate_first(weights: &mut Vec<u32>) {
    let first = &weights[0];
    weights.push(1);
    weights.push(*first);
}

fn shout_all(names: Vec<String>) -> Vec<String> {
    let mut out = Vec::new();
    for n in &names {
        out.push(n + "!");
    }
    out
}

fn main() {
    let mut v = vec![3, 5, 7];
    repair_all(&mut v);
    duplicate_first(&mut v);
    println!("{:?} total {}", v, total(&v));
}
