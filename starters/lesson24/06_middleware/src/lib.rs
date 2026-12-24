#[cfg(test)]
mod testkit;

use axum::Router;
use axum::extract::Request;
use axum::http::{HeaderValue, StatusCode};
use axum::middleware::{self, Next};
use axum::response::Response;
use axum::routing::get;

async fn harbor() -> &'static str {
    "Welcome"
}

async fn gold() -> &'static str {
    "1000 gold"
}

async fn require_pass(req: Request, next: Next) -> Result<Response, StatusCode> {
    match req.headers().get("x-harbor-pass") {
        Some(pass) if pass == "s3cret" => Ok(next.run(req).await),
        _ => Err(StatusCode::UNAUTHORIZED),
    }
}

async fn stamp(req: Request, next: Next) -> Response {
    todo!()
}

pub fn app() -> Router {
    let customs = Router::new().route("/gold", get(gold));
    Router::new().route("/", get(harbor)).nest("/customs", customs).layer(middleware::from_fn(require_pass))
}
