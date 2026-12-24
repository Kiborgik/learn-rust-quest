use crate::domain::{BoardError, NewQuest, Quest, Summary};
use crate::store::{AppError, Store};
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
pub struct Filter {
    pub done: Option<bool>,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        todo!()
    }
}

pub fn router(store: Store) -> Router {
    todo!()
}
