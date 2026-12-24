#[cfg(test)]
mod testkit;

use axum::http::{StatusCode, header};
use axum::routing::post;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct NewShip {
    name: String,
    cargo: String,
}

#[derive(Serialize)]
pub struct Ship {
    id: u32,
    name: String,
    cargo: String,
    dock: u32,
}

async fn create(Json(new): Json<NewShip>) -> Json<Ship> {
    Json(Ship { id: 1, name: new.name, cargo: new.cargo, dock: 1 })
}

pub fn app() -> Router {
    Router::new().route("/ships", post(create))
}
