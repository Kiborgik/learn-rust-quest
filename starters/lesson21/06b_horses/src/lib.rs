use std::time::Duration;
use tokio::task::JoinSet;
use tokio::time::sleep;

const HOUR: Duration = Duration::from_secs(3600);

async fn deliver(parcel: u32, hours: u32) -> u32 {
    sleep(hours * HOUR).await;
    parcel
}

pub async fn deliver_all(parcels: Vec<(u32, u32)>, horses: usize) -> Vec<u32> {
    let mut riders = JoinSet::new();
    for (parcel, hours) in parcels {
        riders.spawn(deliver(parcel, hours));
    }
    riders.join_all().await
}

pub async fn fastest(parcels: Vec<(u32, u32)>) -> Option<u32> {
    todo!()
}
