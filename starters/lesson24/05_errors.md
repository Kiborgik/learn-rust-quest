---
skill: One error type | Implement `IntoResponse` once, and every handler can use `?`.
crates: axum serde serde_json tokio
test crates: http-body-util tower
uses: testkit.rs
---
# Polite Refusals

> "Something went wrong," says your server. That doesn't help the captain. He needs a clear reason, and always in the same form.

A handler can return a `Result`. Both types only need the trait `IntoResponse`. So write **one** error type and implement the trait for it:

```rust
use axum::Json;
use axum::extract::Path;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::json;

enum Refusal {
    Closed,
    TooShallow(u32),
}

impl IntoResponse for Refusal {
    fn into_response(self) -> Response {
        let (status, reason) = match self {
            Refusal::Closed => (StatusCode::FORBIDDEN, "the dock is closed".to_string()),
            Refusal::TooShallow(m) => (StatusCode::CONFLICT, format!("only {m} m deep")),
        };
        (status, Json(json!({ "error": reason }))).into_response()
    }
}

async fn dock(Path(number): Path<u32>) -> Result<String, Refusal> {
    match number {
        13 => Err(Refusal::Closed),
        7 => Err(Refusal::TooShallow(3)),
        _ => Ok(format!("welcome to dock {number}")),
    }
}
```

Now every handler can use `?`, and all errors look the same.

## Task

`ApiError` always answers with a 500. Answer like this instead:

| Error | Status | JSON |
|---|---|---|
| `NotFound(9)` | 404 | `{"error": "ship 9 not found"}` |
| `TooHeavy(500)` | 400 | `{"error": "cargo 500 is not in 1..=100"}` |

## Checks

```checks
use crate::testkit::{get, send};

#[tokio::test]
found
    let r = get(&app(), "/ships/1").await;
    r.status == StatusCode::OK
    r.json() == json!({"id": 1, "name": "Argo", "cargo": 12})
    let r = send(&app(), "PUT", "/ships/2/cargo/31", &[], "").await;
    r.json()["cargo"] == 31

#[tokio::test]
not_found
    let r = get(&app(), "/ships/9").await;
    r.status == StatusCode::NOT_FOUND
    r.json() == json!({"error": "ship 9 not found"})
    let r = send(&app(), "PUT", "/ships/9/cargo/5", &[], "").await;
    r.status == StatusCode::NOT_FOUND

#[tokio::test]
too_heavy
    let r = send(&app(), "PUT", "/ships/1/cargo/500", &[], "").await;
    r.status == StatusCode::BAD_REQUEST
    r.json() == json!({"error": "cargo 500 is not in 1..=100"})
```

## Hints

- `let (status, reason) = match self { ApiError::NotFound(id) => (StatusCode::NOT_FOUND, format!("ship {id} not found")), ... };`
- `(status, Json(json!({ "error": reason }))).into_response()`

## Solution

```diff src/lib.rs
     fn into_response(self) -> Response {
-        (StatusCode::INTERNAL_SERVER_ERROR, "something went wrong").into_response()
+        let (status, reason) = match self {
+            ApiError::NotFound(id) => (StatusCode::NOT_FOUND, format!("ship {id} not found")),
+            ApiError::TooHeavy(tons) => (StatusCode::BAD_REQUEST, format!("cargo {tons} is not in 1..=100")),
+        };
+        (status, Json(json!({ "error": reason }))).into_response()
```

## Quiz

What allows a handler to return `Result<Json<Ship>, ApiError>`?

- [ ] `ApiError` has the trait `Error`
- [x] both sides can become an answer: they are `IntoResponse`
- [ ] `axum` catches panics
- [ ] every `Err` turns into a 500

`axum` turns both into an answer. `Ok` and `Err` only decide which one it sends.
