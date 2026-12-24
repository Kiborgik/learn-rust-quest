macro_rules! ensure {
    ($condition:expr, $message:expr) => {
        if !$condition {
            println!($message);
        }
    };
}

fn pay(prices: &[u32], budget: u32) -> Result<u32, String> {
    let total: u32 = prices.iter().sum();
    ensure!(total > 0, "nothing to pay");
    ensure!(total <= budget, "need {} gold but have {}", total, budget);
    Ok(total)
}

fn main() {
    println!("{:?}", pay(&[30, 50], 100));
    println!("{:?}", pay(&[30, 50], 10));
}
