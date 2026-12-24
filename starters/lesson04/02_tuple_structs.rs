struct Gold(u32);
struct Silver(u32);

fn gold_to_silver(g: Gold) -> Silver {
    Silver(g * 100)
}

fn total_value(gold: Gold, silver: Silver) -> u32 {
    gold.0 * 100 + silver.0
}

fn treasure() -> u32 {
    total_value(Silver(50), Gold(2))
}

struct Point3(i32, i32, i32);

fn manhattan(p: &Point3) -> i32 {
    todo!()
}

fn main() {
    println!("3 gold = {} silver", gold_to_silver(Gold(3)).0);
    println!("Treasure: {} silver", treasure());
    println!("Distance: {}", manhattan(&Point3(1, -2, 3)));
}
