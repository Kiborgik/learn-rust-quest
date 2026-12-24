fn main() {
    let mut shop = Shop::new(100);
    shop.restock("apple", 5);
    println!("{}", shop.inventory_report());
}
