use std::collections::HashMap;

fn count_coins(coins: &[&str]) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for coin in coins {
        counts.insert(coin.to_string(), 1);
    }
    counts
}

fn word_lengths(text: &str) -> HashMap<usize, Vec<String>> {
    todo!()
}

fn main() {
    let c = count_coins(&["gold", "silver", "gold"]);
    println!("gold coins: {}", c["gold"]);
}
