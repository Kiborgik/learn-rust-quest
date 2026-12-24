pub mod capture;

use capture::Buf;

pub mod town {
    pub fn visit() {
        tracing::debug!("town: buying bread");
        tracing::info!("town: visited");
        tracing::warn!("town: the bridge is out");
    }
}

pub mod dungeon {
    pub fn explore() {
        tracing::debug!("dungeon: checking for traps");
        tracing::info!("dungeon: explored");
    }
}

pub fn logger(buf: Buf, directives: &str) -> impl tracing::Subscriber + Send + Sync {
    tracing_subscriber::fmt()
        .with_writer(buf)
        .with_ansi(false)
        .without_time()
        .with_target(false)
        .with_max_level(tracing::Level::TRACE)
        .finish()
}
