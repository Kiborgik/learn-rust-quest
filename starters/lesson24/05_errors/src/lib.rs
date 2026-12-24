#[cfg(test)]
mod testkit;

use axum::extract::Path;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, put};
use axum::{Json, Router};
use serde::Serialize;
use serde_json::json;

#[derive(Clone, Serialize)]
pub struct Ship {
    id: u32,
    name: &'static str,
    cargo: u32,
}

const SHIPS: [Ship; 2] = [Ship { id: 1, name: "Argo", cargo: 12 }, Ship { id: 2, name: "Beagle", cargo: 30 }];

pub enum ApiError {
    NotFound(u32),
    TooHeavy(u32),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (StatusCode::INTERNAL_SERVER_ERROR, "something went wrong").into_response()
    }
}

fn find(id: u32) -> Result<Ship, ApiError> {
    SHIPS.iter().find(|h| h.id == id).cloned().ok_or(ApiError::NotFound(id))
}

async fn ship(Path(id): Path<u32>) -> Result<Json<Ship>, ApiError> {
    Ok(Json(find(id)?))
}

async fn load(Path((id, tons)): Path<(u32, u32)>) -> Result<Json<Ship>, ApiError> {
    let mut ship = find(id)?;
    if !(1..=100).contains(&tons) {
        return Err(ApiError::TooHeavy(tons));
    }
    ship.cargo = tons;
    Ok(Json(ship))
}

pub fn app() -> Router {
    Router::new().route("/ships/{id}", get(ship)).route("/ships/{id}/cargo/{tons}", put(load))
}
