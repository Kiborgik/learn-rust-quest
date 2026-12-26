---
skill: JSON in a server | `Json` reads a request and writes an answer.
crates: axum serde serde_json tokio
test crates: http-body-util tower
uses: testkit.rs
---
# JSON In and Out

> A new ship sends its data as JSON. Your server has to answer that the ship was **created**, and at which address you find it.

`Json<T>` works in both directions. As a parameter it reads JSON. As an answer it writes JSON:

```rust
use axum::http::{StatusCode, header};
use axum::response::IntoResponse;
use axum::routing::post;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct Order {
    fish: u32,
}

#[derive(Serialize)]
struct Bill {
    gold: u32,
}

async fn order(Json(order): Json<Order>) -> impl IntoResponse {
    let bill = Bill { gold: order.fish * 2 };
    (StatusCode::CREATED, [(header::LOCATION, "/bills/1")], Json(bill))
}

let app: Router = Router::new().route("/orders", post(order));
```

The answer is a tuple: status, headers, content. `impl IntoResponse` means "a type that can become an answer". So you don't have to write the long type.

If the request is wrong, `axum` answers for you. Without the header for JSON it is a 415, for broken JSON a 400, and for a missing field a 422.

One rule: `Json` has to be the **last** parameter, because the body of a request can only be read once.

## Task

`POST /ships` should answer with 201 Created, a header `location: /ships/1` and the ship. Right now it's a 200 without the header.

## Checks

```checks
use crate::testkit::{post_json, send};
use serde_json::json;

#[tokio::test]
created
    let r = post_json(&app(), "/ships", r#"{"name":"Argo","cargo":"rope"}"#).await;
    r.status == StatusCode::CREATED
    r.headers["location"] == "/ships/1"
    r.headers["content-type"] == "application/json"
    r.json() == json!({"id": 1, "name": "Argo", "cargo": "rope", "dock": 1})

#[tokio::test]
bad_requests
    let app = app();
    let r = post_json(&app, "/ships", r#"{"name":"Argo"}"#).await;
    r.status == StatusCode::UNPROCESSABLE_ENTITY
    let r = post_json(&app, "/ships", "{oops").await;
    r.status == StatusCode::BAD_REQUEST
    let r = send(&app, "POST", "/ships", &[], r#"{"name":"Argo","cargo":"rope"}"#).await;
    r.status == StatusCode::UNSUPPORTED_MEDIA_TYPE
```

## Hints

- `async fn create(Json(new): Json<NewShip>) -> impl IntoResponse`
- `(StatusCode::CREATED, [(header::LOCATION, "/ships/1")], Json(ship))`

## Solution

```diff src/lib.rs
 mod testkit;

 use axum::http::{StatusCode, header};
+use axum::response::IntoResponse;
@@
-async fn create(Json(new): Json<NewShip>) -> Json<Ship> {
-    Json(Ship { id: 1, name: new.name, cargo: new.cargo, dock: 1 })
+async fn create(Json(new): Json<NewShip>) -> impl IntoResponse {
+    let ship = Ship { id: 1, name: new.name, cargo: new.cargo, dock: 1 };
+    (StatusCode::CREATED, [(header::LOCATION, "/ships/1")], Json(ship))
```

## Quiz

The JSON is fine, but a required field is missing. What does `axum` answer?

- [ ] 400
- [ ] 415
- [x] 422
- [ ] 500

A 400 means that the JSON is broken. A 422 means that the JSON is fine, but the data doesn't fit the type.
