# 24 · The Harbor Gate

Cheat sheet for web servers with `axum`.

```rust,no_run
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde::Serialize;
use serde_json::json;
use std::sync::{Arc, Mutex};

#[derive(Clone, Serialize)]
struct Ship {
    id: u32,
    name: String,
}

type Harbor = Arc<Mutex<Vec<Ship>>>;

struct Lost(u32);

impl IntoResponse for Lost {
    fn into_response(self) -> Response {
        let reason = json!({ "error": format!("ship {} not found", self.0) });
        (StatusCode::NOT_FOUND, Json(reason)).into_response()
    }
}

async fn ship(State(harbor): State<Harbor>, Path(id): Path<u32>) -> Result<Json<Ship>, Lost> {
    let ships = harbor.lock().unwrap();
    ships.iter().find(|ship| ship.id == id).cloned().map(Json).ok_or(Lost(id))
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let app = Router::new().route("/ships/{id}", get(ship)).with_state(Harbor::default());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    axum::serve(listener, app).await
}
```

## What a handler can ask for

| Argument | Gives you | If it doesn't fit |
|---|---|---|
| `Path(id): Path<u32>` | `{id}` in the address | 400 |
| `Query(q): Query<T>` | `?a=1&b=2` | 400 |
| `State(s): State<S>` | what all requests share | doesn't compile |
| `headers: HeaderMap` | the headers | |
| `Json(v): Json<T>`, last | the JSON | 400, 415 or 422 |
| `text: String`, last | the body as text | 400 |

## Which status?

| Status | Use it if |
|---|---|
| 200, 201, 204 | everything is fine, something was created, there is nothing to return |
| 400, 422 | the request is wrong |
| 401, 403 | the user isn't logged in, or isn't allowed to do this |
| 404, 405 | the address doesn't exist, or not with this method |
| 500, 503 | the server has an error, or it is too busy |

## Good to know

- `.layer(...)` is for the routes that are **already** in this router.
- For logs, compression and CORS, look at the crate `tower-http`.
- Tests call the router directly. No port, no waiting.
- `127.0.0.1` is only for you, `0.0.0.0` is for everybody in the network.

## If you know another language

`app.get("/x/:id", fn)` in Express is `.route("/x/{id}", get(f))`. FastAPI uses type hints for this, and `axum` uses real types.
