use std::collections::HashMap;

fn ledger() -> HashMap<String, u32> {
    let mut map = HashMap::new();
    map
}

fn price_of(map: &HashMap<String, u32>, item: &str) -> u32 {
    map.get(item)
}

fn raise_price(map: &mut HashMap<String, u32>, item: &str, amount: u32) -> bool {
    todo!()
}

fn total_value(map: &HashMap<String, u32>) -> u32 {
    todo!()
}

fn main() {
    let mut m = ledger();
    raise_price(&mut m, "potion", 2);
    println!("potion costs {}", price_of(&m, "potion"));
    println!("everything costs {}", total_value(&m));
}
