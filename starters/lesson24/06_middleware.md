---
skill: Middleware | `.layer` runs before and after the routes you already added.
crates: axum serde serde_json tokio
test crates: http-body-util tower
uses: testkit.rs
---
# The Gatekeeper

> Only one part of the harbor needs a guard. But now the guard stands at the main gate, and nobody can come in.

**Middleware** is code that runs before and after your handlers. It sees every request and every answer:

```rust
use axum::Router;
use axum::extract::Request;
use axum::http::{HeaderValue, StatusCode};
use axum::middleware::{self, Next};
use axum::response::Response;
use axum::routing::get;

async fn no_pirates(request: Request, next: Next) -> Result<Response, StatusCode> {
    if request.headers().contains_key("x-pirate") {
        return Err(StatusCode::FORBIDDEN);
    }
    let mut answer = next.run(request).await;
    answer.headers_mut().insert("x-checked", HeaderValue::from_static("yes"));
    Ok(answer)
}

let tavern = Router::new().route("/rum", get(|| async { "cheers" })).layer(middleware::from_fn(no_pirates));
let app: Router = Router::new().route("/", get(|| async { "hi" })).nest("/tavern", tavern);
```

- `next.run(request)` calls the handler. If you return before that, the handler never runs.
- `.layer(...)` is for all routes that are already in **this** router. Here it is only the tavern.
- `nest` puts one router under an address of another one: `/tavern/rum`.

## Task

1. Only `/customs/...` needs the pass. All other routes are open.
2. `stamp` adds the header `x-harbor: open` to **every** answer, also to errors.

## Checks

```checks
use crate::testkit::{get, send};

#[tokio::test]
the_harbor_is_open
    let r = get(&app(), "/").await;
    r.status == StatusCode::OK
    r.body == "Welcome"

#[tokio::test]
the_customs_house_is_locked
    let r = get(&app(), "/customs/gold").await;
    r.status == StatusCode::UNAUTHORIZED
    let r = send(&app(), "GET", "/customs/gold", &[("x-harbor-pass", "guess")], "").await;
    r.status == StatusCode::UNAUTHORIZED
    let r = send(&app(), "GET", "/customs/gold", &[("x-harbor-pass", "s3cret")], "").await;
    r.status == StatusCode::OK
    r.body == "1000 gold"

#[tokio::test]
everything_is_stamped
    get(&app(), "/").await.headers["x-harbor"] == "open"
    get(&app(), "/customs/gold").await.headers["x-harbor"] == "open"
```

## Hints

- Move the layer with `require_pass` to the router `customs`.
- `let mut answer = next.run(req).await; answer.headers_mut().insert("x-harbor", HeaderValue::from_static("open")); answer`
- Write `.layer(middleware::from_fn(stamp))` at the end of the main router.

## Solution

```diff src/lib.rs
 async fn stamp(req: Request, next: Next) -> Response {
-    todo!()
+    let mut answer = next.run(req).await;
+    answer.headers_mut().insert("x-harbor", HeaderValue::from_static("open"));
+    answer
@@
 pub fn app() -> Router {
-    let customs = Router::new().route("/gold", get(gold));
-    Router::new().route("/", get(harbor)).nest("/customs", customs).layer(middleware::from_fn(require_pass))
+    let customs = Router::new().route("/gold", get(gold)).layer(middleware::from_fn(require_pass));
+    Router::new().route("/", get(harbor)).nest("/customs", customs).layer(middleware::from_fn(stamp))
```

## Quiz

For which routes does `.layer(...)` work?

- [ ] for all routes in the program
- [x] for the routes that are already in this router
- [ ] only for the next one
- [ ] for all routes with the same address

If you add a route **after** the layer, the layer doesn't protect it. So the order is important.
