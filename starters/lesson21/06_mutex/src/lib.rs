use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::time::sleep;

async fn count_coins(amount: u32) -> u32 {
    sleep(Duration::from_millis(10 * amount as u64)).await;
    amount
}

pub async fn deposit_all(amounts: Vec<u32>) -> u32 {
    let vault = Arc::new(Mutex::new(0u32));
    let mut handles = Vec::new();
    for a in amounts {
        let vault = vault.clone();
        handles.push(tokio::spawn(async move {
            let mut guard = vault.lock().unwrap();
            let counted = count_coins(a).await;
            *guard += counted;
        }));
    }
    for h in handles {
        h.await.unwrap();
    }
    *vault.lock().unwrap()
}

pub fn crunch(n: u64) -> u64 {
    (1..=n).map(|i| i % 7).sum()
}

pub async fn heavy_sum(n: u64) -> u64 {
    todo!()
}
