---
skill: Extractors | The parameters of a handler say what it needs.
crates: axum serde serde_json tokio
test crates: http-body-util tower
uses: testkit.rs
---
# Doors and Signs

> A captain asks for dock 7, or he searches for a ship by its name. You have to read the number and the name from the address.

A handler says in its parameters what it needs. `axum` reads it from the request. This is called an **extractor**:

```rust
use axum::Router;
use axum::extract::{Path, Query};
use axum::routing::get;
use serde::Deserialize;

#[derive(Deserialize)]
struct Search {
    flag: String,
    page: Option<u32>,
}

async fn dock(Path(number): Path<u32>) -> String {
    format!("dock {number}")
}

async fn search(Query(q): Query<Search>) -> String {
    format!("{} ships, page {}", q.flag, q.page.unwrap_or(1))
}

let app: Router = Router::new().route("/docks/{number}", get(dock)).route("/search", get(search));
```

- `/docks/7` calls `dock` with 7. `/docks/seven` gets a 400, and your function never runs.
- `/search?flag=red` works, because `page` is an `Option`.
- `Path(number): Path<u32>` takes the number out of the `Path` directly.

## Task

1. The app panics when it starts. Read the message, and fix the route.
2. `GET /greet?name=Ferris` answers "Ahoy, Ferris!". Without a name: "Ahoy, stranger!"

## Checks

```checks
use crate::testkit::get;
use axum::http::StatusCode;

#[tokio::test]
path
    let r = get(&app(), "/ships/7").await;
    r.status == StatusCode::OK
    r.body == "ship #7"

#[tokio::test]
bad_path_is_400
    let r = get(&app(), "/ships/seven").await;
    r.status == StatusCode::BAD_REQUEST

#[tokio::test]
query
    get(&app(), "/greet?name=Ferris").await.body == "Ahoy, Ferris!"
    get(&app(), "/greet?name=dark%20elf").await.body == "Ahoy, dark elf!"
    get(&app(), "/greet").await.body == "Ahoy, stranger!"
```

## Hints

- `:id` is the old way to write it. Today it's `{id}`.
- `q.name` is an `Option<String>`, so `q.name.unwrap_or("stranger".to_string())`.

## Solution

```diff src/lib.rs
 async fn greet(Query(q): Query<Greet>) -> String {
-    todo!()
+    format!("Ahoy, {}!", q.name.unwrap_or("stranger".to_string()))
@@
 pub fn app() -> Router {
-    Router::new().route("/ships/:id", get(ship)).route("/greet", get(greet))
+    Router::new().route("/ships/{id}", get(ship)).route("/greet", get(greet))
```

## Quiz

A handler takes a `Path<u32>`. Somebody asks for `/ships/abc`. What happens?

- [ ] the number is 0
- [ ] the handler panics
- [x] they get a 400, and your handler never runs
- [ ] they get a 404

`axum` checks the type first. Your handler only runs with a good value.
