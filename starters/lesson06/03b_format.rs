fn main() {
    println!("|{}|{}|", "ITEM", "PRICE");
    for (item, price) in [("apple", 0.5), ("sword", 49.99), ("dragon", 1200.0)] {
        println!("|{item}|{price}|");
    }
    println!("Stall {} is open.", 7);
    println!("Secret door: {} = {}", 42, 42);
}
