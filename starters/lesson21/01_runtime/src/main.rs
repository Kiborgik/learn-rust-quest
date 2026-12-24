use std::thread;
use std::time::Duration;

async fn brew(potion: &str, secs: u64) -> String {
    thread::sleep(Duration::from_secs(secs));
    format!("{potion} is ready")
}

async fn main() {
    println!("{}", brew("tea", 1).await);
}
