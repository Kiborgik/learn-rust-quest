#[cfg(test)]
mod scales;
#[cfg(test)]
mod tally;

fn squares(count: u64) -> Vec<u64> {
    let mut all = Vec::new();
    for n in 0..count {
        all.push(n * n);
    }
    all
}

fn banner(names: &[&str]) -> String {
    let mut text = String::new();
    for name in names {
        text = text + name + "!";
    }
    text
}

fn main() {
    println!("{:?} {}", squares(4), banner(&["Lumi", "Corro"]));
}
