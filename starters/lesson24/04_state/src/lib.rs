#[cfg(test)]
mod testkit;

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use std::sync::{Arc, Mutex};

#[derive(Clone, Default)]
pub struct AppState {
    ships: Arc<Mutex<Vec<String>>>,
}

async fn list(State(state): State<AppState>) -> Json<Vec<String>> {
    Json(state.ships.lock().unwrap().clone())
}

async fn add(State(state): State<AppState>, name: String) -> StatusCode {
    state.ships.lock().unwrap().push(name);
    StatusCode::CREATED
}

async fn count(State(state): State<AppState>) -> String {
    todo!()
}

pub fn app() -> Router {
    Router::new().route("/ships", get(list).post(add)).route("/ships/count", get(count))
}
