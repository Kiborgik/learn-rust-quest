use std::time::Duration;
use tokio::time::{sleep, timeout};

async fn oracle(delay: u64) -> String {
    sleep(Duration::from_secs(delay)).await;
    "yes".into()
}

async fn ride(name: &'static str, secs: u64) -> &'static str {
    sleep(Duration::from_secs(secs)).await;
    name
}

pub async fn ask_with_patience(delay: u64, patience: u64) -> Result<String, &'static str> {
    todo!()
}

pub async fn race(red_secs: u64, blue_secs: u64) -> &'static str {
    todo!()
}
