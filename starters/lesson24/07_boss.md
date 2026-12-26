---
skill: Check and act together | Look and take under one lock, or somebody is faster.
crates: axum serde serde_json tokio
test crates: http-body-util tower
uses: testkit.rs tide.rs
fight: score 100 waves
---
# The Harbor Colossus

> A giant stands above the harbor. "Tonight you get one hundred visitors," it says. "I count the unhappy ones."

```art
                          ___
                         /   \
                        | - - |
                        |  >  |
                   __    \_=_/    __
                  /  \____|_|____/  \
                 | |\     . .     /| |
                 | | \     .     / | |
                 |_|  |    .    |  |_|
                      |   ___   |
                     /   /   \   \
                    /   /     \   \
           ~ ~     |   |  |\   |   |     ~ ~
              ~    |   |  |_\  |   |    ~
         ____   ~  |___| _|___ |___|  ~   ____
        |    |```~~|###| \____/|###|```~~|    |
        |    |```````````````````````````|    |
```

Your harbor has five docks. All night, ships arrive, ask questions and leave, in any order. Each wrong answer is one HP. The log shows the first four.

## Task

| Request | Answer |
|---|---|
| `POST /ships` with `{"name": "Argo"}` | 201 and `{"id": 1, "name": "Argo", "dock": 1}` |
| `GET /ships` | 200 and all ships in the harbor, oldest first |
| `GET /ships/1` | 200 and the ship, or 404 |
| `DELETE /ships/1` | 204, or 404. The dock is free again |

- You can use any free dock from 1 to 5.
- If all five docks are taken, answer 503. If the name has only spaces, answer 400. Remove the spaces around a name.
- An id is never used twice.
- Every error is JSON with a reason: `{"error": "..."}`

## Checks

```checks
#[tokio::test]
the_fight
    let unhappy = tide::unhappy_visitors(&app()).await;
    unhappy.iter().take(4).for_each(|visitor| println!("{visitor}"));
    println!("{} of 100 visitors are unhappy.", unhappy.len());
    HP: unhappy.len()

#[tokio::test]
every_app_is_a_new_harbor
    testkit::post_json(&app(), "/ships", r#"{"name": "Argo"}"#).await;
    testkit::get(&app(), "/ships").await.body == "[]"
```

## Hints

- One struct with `ships: Vec<Ship>` and `last_id: u32`, shared as `Arc<Mutex<...>>`.
- `.route("/ships", get(list).post(arrive)).route("/ships/{id}", get(one).delete(leave)).with_state(...)`
- A free dock: `(1..=5).find(|dock| harbor.ships.iter().all(|ship| ship.dock != *dock))`. Find the dock and add the ship under the **same** lock.
- One `ApiError` with three variants, like in quest 24-5. `leave` returns `Result<StatusCode, ApiError>` with `StatusCode::NO_CONTENT`.

## Solution

```diff src/lib.rs
 mod tide;

+use axum::extract::{Path, State};
+use axum::http::StatusCode;
+use axum::response::{IntoResponse, Response};
@@
 use serde::{Deserialize, Serialize};
+use serde_json::json;
+use std::sync::{Arc, Mutex};
@@
 pub struct NewShip {
     pub name: String,
 }

-async fn list() -> Json<Vec<Ship>> {
-    Json(Vec::new())
+#[derive(Default)]
+struct Harbor {
+    ships: Vec<Ship>,
+    last_id: u32,
 }

+type Shared = Arc<Mutex<Harbor>>;
+
+enum ApiError {
+    NoName,
+    Full,
+    NotFound(u32),
+}
+
+impl IntoResponse for ApiError {
+    fn into_response(self) -> Response {
+        let (status, reason) = match self {
+            ApiError::NoName => (StatusCode::BAD_REQUEST, "a ship needs a name".to_string()),
+            ApiError::Full => (StatusCode::SERVICE_UNAVAILABLE, "all docks are taken".to_string()),
+            ApiError::NotFound(id) => (StatusCode::NOT_FOUND, format!("there is no ship {id}")),
+        };
+        (status, Json(json!({ "error": reason }))).into_response()
+    }
+}
+
+async fn list(State(harbor): State<Shared>) -> Json<Vec<Ship>> {
+    Json(harbor.lock().unwrap().ships.clone())
+}
+
+async fn arrive(State(harbor): State<Shared>, Json(new): Json<NewShip>) -> Result<(StatusCode, Json<Ship>), ApiError> {
+    let name = new.name.trim().to_string();
+    if name.is_empty() {
+        return Err(ApiError::NoName);
+    }
+    let mut harbor = harbor.lock().unwrap();
+    let is_free = |dock: &u32| harbor.ships.iter().all(|ship| ship.dock != *dock);
+    let dock = (1..=5).find(is_free).ok_or(ApiError::Full)?;
+    harbor.last_id += 1;
+    let ship = Ship { id: harbor.last_id, name, dock };
+    harbor.ships.push(ship.clone());
+    Ok((StatusCode::CREATED, Json(ship)))
+}
+
+async fn one(State(harbor): State<Shared>, Path(id): Path<u32>) -> Result<Json<Ship>, ApiError> {
+    let harbor = harbor.lock().unwrap();
+    let ship = harbor.ships.iter().find(|ship| ship.id == id);
+    ship.cloned().map(Json).ok_or(ApiError::NotFound(id))
+}
+
+async fn leave(State(harbor): State<Shared>, Path(id): Path<u32>) -> Result<StatusCode, ApiError> {
+    let mut harbor = harbor.lock().unwrap();
+    let place = harbor.ships.iter().position(|ship| ship.id == id).ok_or(ApiError::NotFound(id))?;
+    harbor.ships.remove(place);
+    Ok(StatusCode::NO_CONTENT)
+}
+
 pub fn app() -> Router {
-    Router::new().route("/ships", get(list))
+    Router::new()
+        .route("/ships", get(list).post(arrive))
+        .route("/ships/{id}", get(one).delete(leave))
+        .with_state(Shared::default())
```

## Quiz

Two ships ask for the last free dock at the same moment. Why does only one of them get it?

- [ ] the router handles only one request at a time
- [ ] because their ids are different
- [x] you look for a dock and take it under one lock
- [ ] this can never happen

If you unlock between the two steps, another ship can take the same dock.
