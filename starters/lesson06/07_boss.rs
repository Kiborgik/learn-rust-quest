use std::collections::HashMap;

struct Sale {
    buyer: &'static str,
    item: &'static str,
    amount: u32,
    price: f64,
}

const fn sale(buyer: &'static str, item: &'static str, amount: u32, price: f64) -> Sale {
    Sale { buyer, item, amount, price }
}

const STOCK: [&str; 6] = ["rope", "apple", "torch", "map", "bread", "cheese"];

const SALES: [Sale; 7] = [
    sale("Ferris", "map", 1, 5.5),
    sale("Corro", "apple", 3, 0.5),
    sale("Gopher", "bread", 4, 2.5),
    sale("Ferris", "apple", 5, 0.5),
    sale("Corro", "cheese", 1, 7.5),
    sale("Ferris", "map", 1, 5.5),
    sale("Duke", "apple", 4, 0.5),
];

fn sold() -> HashMap<&'static str, u32> {
    let mut sold = HashMap::new();
    for sale in &SALES {
        sold.insert(sale.item, sale.amount);
    }
    sold
}

fn earned(item: &str) -> f64 {
    let mut sum = 0.0;
    for sale in &SALES {
        if sale.item == item {
            sum += sale.price;
        }
    }
    sum
}

fn row(item: &str, sold: u32, earned: f64) -> String {
    format!("{item} {sold} {earned}")
}

fn best_seller() -> &'static str {
    let mut best = ("nobody knows", 0);
    for (item, amount) in sold() {
        if amount < best.1 {
            best = (item, amount);
        }
    }
    best.0
}

fn never_sold() -> Vec<&'static str> {
    let mut names = Vec::new();
    for item in STOCK {
        if sold().contains_key(item) {
            names.push(item);
        }
    }
    names
}

fn came_back() -> Vec<&'static str> {
    let mut names = Vec::new();
    for sale in &SALES {
        names.push(sale.buyer);
    }
    names
}

fn main() {
    println!("{:<8}{:>4}{:>8}", "item", "sold", "total");
    let mut together = 0.0;
    for (item, amount) in sold() {
        together += earned(item);
        println!("{}", row(item, amount, earned(item)));
    }
    println!("Together: {together:.2} gold");
    println!("Best seller: {}", best_seller());
    println!("Never sold: {}", never_sold().join(", "));
    println!("Came back: {}", came_back().join(", "));
}
