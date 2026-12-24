pub mod capture;

use tokio::task::yield_now;
use tracing::{Instrument, info, info_span};

pub async fn deliver(id: u32) {
    let span = info_span!("courier", id);
    let _guard = span.enter();
    info!("picked up parcel {id}");
    yield_now().await;
    info!("delivered parcel {id}");
}
