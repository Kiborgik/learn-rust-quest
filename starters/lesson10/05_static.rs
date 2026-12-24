fn rank_name(level: usize) -> &str {
    if level < RANKS.len() { RANKS[level] } else { "Legend" }
}

struct Vault<T: 'static> {
    items: Vec<T>,
}

impl<T: 'static> Vault<T> {
    fn new() -> Self {
        Vault { items: Vec::new() }
    }
    fn store(&mut self, item: T) {
        self.items.push(item);
    }
}

fn remember(vault: &mut Vault<&String>, memory: &String) {
    vault.store(memory);
}

fn main() {
    println!("{}", rank_name(1));
}
