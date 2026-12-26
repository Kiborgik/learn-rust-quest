---
skill: Shared state | Every request gets a clone, and the `Arc` shares one list.
crates: axum serde serde_json tokio
test crates: http-body-util tower
uses: testkit.rs
---
# One List for All

> Many captains talk to your server at the same time. But there is only one list of ships.

Many requests run at the same time. If they share data, you need two things from region 12: `Arc` to share the data, and `Mutex` to change it.

```rust
use axum::Router;
use axum::extract::State;
use axum::routing::get;
use std::sync::{Arc, Mutex};

#[derive(Clone, Default)]
struct Lighthouse {
    guests: Arc<Mutex<u32>>,
}

async fn visit(State(house): State<Lighthouse>) -> String {
    let mut guests = house.guests.lock().unwrap();
    *guests += 1;
    format!("guest number {guests}")
}

let app: Router = Router::new().route("/visit", get(visit)).with_state(Lighthouse::default());
```

- Every request gets a **clone** of the state. With an `Arc` in it, all clones use the same data.
- Write `with_state` at the end. Without it, the router has the wrong type.
- Don't keep the lock during an `.await`.

## Task

1. It doesn't compile, because the router has no state.
2. `GET /ships/count` answers with the number of ships, as text.

## Checks

```checks
use crate::testkit::{get, send};
use serde_json::json;

#[tokio::test]
ships_are_stored
    let app = app();
    get(&app, "/ships/count").await.body == "0"
    for name in ["Argo", "Beagle"] {
        assert_eq!(send(&app, "POST", "/ships", &[], name).await.status, StatusCode::CREATED);
    }
    get(&app, "/ships").await.json() == json!(["Argo", "Beagle"])
    get(&app, "/ships/count").await.body == "2"

#[tokio::test]
each_app_has_its_own_list
    let a = app();
    send(&a, "POST", "/ships", &[], "Argo").await;
    get(&app(), "/ships/count").await.body == "0"
```

## Hints

- "expected `Router`, found `Router<AppState>`": put `.with_state(AppState::default())` at the end.
- `state.ships.lock().unwrap().len().to_string()`

## Solution

```diff src/lib.rs
 async fn count(State(state): State<AppState>) -> String {
-    todo!()
+    state.ships.lock().unwrap().len().to_string()
@@
 pub fn app() -> Router {
-    Router::new().route("/ships", get(list).post(add)).route("/ships/count", get(count))
+    Router::new().route("/ships", get(list).post(add)).route("/ships/count", get(count)).with_state(AppState::default())
```

## Quiz

Why is there an `Arc` in the state?

- [ ] `axum` wants an `Arc` around everything
- [x] every request gets a clone, and the `Arc` makes them share one list
- [ ] it makes the `Mutex` faster
- [ ] a `Mutex` doesn't work without it

With a clone of the whole list, every request would change its own copy. Then the changes are lost.
