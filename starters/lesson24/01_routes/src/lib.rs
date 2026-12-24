#[cfg(test)]
mod testkit;

use axum::Router;
use axum::http::StatusCode;
use axum::routing::{get, post};

async fn harbor() -> &'static str {
    "Welcome to the harbor"
}

async fn health() -> &'static str {
    "ok"
}

pub fn app() -> Router {
    Router::new().route("/", get(harbor)).route("/health", post(health))
}
