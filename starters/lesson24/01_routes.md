---
skill: Routers | A router maps each address to a function.
crates: axum serde serde_json tokio
test crates: http-body-util tower
uses: testkit.rs
---
# Open the Gates

> Until now, your program asked other servers. Now you write a server of your own. It is a harbor, and the ships are its guests.

`axum` is the web framework from the makers of `tokio`. A server is a `Router`: a list of addresses, and for each one a function that answers.

```rust
use axum::Router;
use axum::http::StatusCode;
use axum::routing::get;

async fn hello() -> &'static str {
    "hi"
}

async fn lost() -> (StatusCode, &'static str) {
    (StatusCode::NOT_FOUND, "nothing here")
}

let app: Router = Router::new().route("/", get(hello)).fallback(lost);
```

- Such a function is called a **handler**. It can return a text, a status, or both.
- `get(list).post(add)` puts two methods on one address.
- `fallback` answers all other addresses.

The tests call the router directly, without a network.

## Task

1. `GET /health` should answer "ok". The route is wrong.
2. Write `not_found`: 404 and "no such pier", for every unknown address.

## Checks

```checks
use crate::testkit::{get, send};

#[tokio::test]
the_harbor
    let r = get(&app(), "/").await;
    r.status == StatusCode::OK
    r.body == "Welcome to the harbor"

#[tokio::test]
health_check
    let r = get(&app(), "/health").await;
    r.status == StatusCode::OK
    r.body == "ok"

#[tokio::test]
wrong_method
    let r = send(&app(), "DELETE", "/", &[], "").await;
    r.status == StatusCode::METHOD_NOT_ALLOWED

#[tokio::test]
an_unknown_address
    let r = get(&app(), "/atlantis").await;
    r.status == StatusCode::NOT_FOUND
    r.body == "no such pier"
```

## Hints

- `GET /health` gets a 405: the route only knows `POST`.
- `async fn not_found() -> (StatusCode, &'static str) { (StatusCode::NOT_FOUND, "no such pier") }`
- `.fallback(not_found)` at the end of the router.

## Solution

```diff src/lib.rs
 mod testkit;

 use axum::Router;
 use axum::http::StatusCode;
-use axum::routing::{get, post};
+use axum::routing::get;
@@
 async fn health() -> &'static str {
     "ok"
 }

+async fn not_found() -> (StatusCode, &'static str) {
+    (StatusCode::NOT_FOUND, "no such pier")
+}
+
 pub fn app() -> Router {
-    Router::new().route("/", get(harbor)).route("/health", post(health))
+    Router::new().route("/", get(harbor)).route("/health", get(health)).fallback(not_found)
```

## Quiz

A route only has `GET`, and a request with `DELETE` comes in. What does `axum` answer?

- [ ] 404 Not Found
- [x] 405 Method Not Allowed
- [ ] 500
- [ ] it runs the `GET` handler

The address exists, but not with this method. A 404 is for addresses that don't exist.
