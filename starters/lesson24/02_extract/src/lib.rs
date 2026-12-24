#[cfg(test)]
mod testkit;

use axum::Router;
use axum::extract::{Path, Query};
use axum::routing::get;
use serde::Deserialize;

async fn ship(Path(id): Path<u32>) -> String {
    format!("ship #{id}")
}

#[derive(Deserialize)]
pub struct Greet {
    name: Option<String>,
}

async fn greet(Query(q): Query<Greet>) -> String {
    todo!()
}

pub fn app() -> Router {
    Router::new().route("/ships/:id", get(ship)).route("/greet", get(greet))
}
