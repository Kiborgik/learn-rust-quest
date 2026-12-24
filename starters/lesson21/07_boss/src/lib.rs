mod storm;

use std::sync::Arc;
use storm::Storm;

pub async fn deliver_all(storm: Arc<Storm>, parcels: u32) {
    for parcel in 1..=parcels {
        let _ = storm.ride(parcel).await;
    }
}
