pub mod capture;

use tracing::{info, info_span};

pub fn run_quest(name: &str, steps: u32) {
    info!("started");
    for n in 1..=steps {
        info!("working");
    }
    info!("finished");
}
