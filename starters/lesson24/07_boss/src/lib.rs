#[cfg(test)]
mod testkit;
#[cfg(test)]
mod tide;

use axum::routing::get;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
pub struct Ship {
    pub id: u32,
    pub name: String,
    pub dock: u32,
}

#[derive(Deserialize)]
pub struct NewShip {
    pub name: String,
}

async fn list() -> Json<Vec<Ship>> {
    Json(Vec::new())
}

pub fn app() -> Router {
    Router::new().route("/ships", get(list))
}
