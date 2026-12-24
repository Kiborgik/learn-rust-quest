fn level(entry: &str) -> u32 {
    entry.split(':').nth(1).unwrap_or("0").parse().unwrap_or(0)
}

fn levels(roster: &str) -> Vec<u32> {
    roster.split(',').map(level).collect()
}

fn average(levels: &[u32]) -> f64 {
    let sum: u32 = levels[1..].iter().sum();
    f64::from(sum) / levels.len() as f64
}

fn main() {
    let levels = levels("Ferris:12, Lumi: 30, Corro:7, Ada :21");
    println!("levels: {levels:?}");
    println!("average: {}", average(&levels));
}
