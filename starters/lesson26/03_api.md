---
skill: The API layer | A handler is one line, and errors get their status once.
package: guildboard
stage: 3
open: src/api.rs
uses: testkit.rs
crates: axum
test crates: http-body-util tower
---
# The Front Desk

> Nobody from outside talks to the database directly. They ask your API, and it gives them a clear answer.

The **api** does very little. It reads the request, calls the store, and returns the answer. A handler is often only one line:

```rust,ignore
async fn one(State(store): State<Store>, Path(id): Path<i64>) -> Result<Json<Quest>, AppError> {
    Ok(Json(store.get(id).await?))
}
```

You write the status for each error only **once**, in `into_response`:

| Status | Means | Here |
|---|---|---|
| 422 | your input breaks a rule | `EmptyTitle`, `BadReward` |
| 404 | no such thing | `NotFound` |
| 409 | right request, wrong moment | `AlreadyDone` |
| 500 | our fault | `Db` |

Never show a database error to a user. It can tell strangers how your tables look. Answer only "internal error".

## Task

In `src/api.rs`:

1. `into_response` answers with the status from the table and `{"error": "..."}`.
2. `router` with these routes:

| Route | Answer |
|---|---|
| `GET /health` | "ok" |
| `GET /quests`, also with `?done=true` | the list |
| `POST /quests` | 201 and the new quest |
| `GET /quests/{id}` | the quest |
| `POST /quests/{id}/finish` | the finished quest |
| `GET /summary` | the summary of all quests |

## Checks

```checks
mod testkit;

use api::router;
use axum::Router;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use serde_json::json;
use store::{AppError, Store};
use testkit::{get, post_json, send};

async fn app() -> Router {
    router(Store::open("sqlite::memory:").await.unwrap())
}

#[tokio::test]
health
    get(&app().await, "/health").await.body == "ok"

#[tokio::test]
posting_and_reading
    let app = app().await;
    let r = post_json(&app, "/quests", r#"{"title":"Slay the slime","reward":50}"#).await;
    r.status == StatusCode::CREATED
    r.json() == json!({"id": 1, "title": "Slay the slime", "reward": 50, "done": false})
    post_json(&app, "/quests", r#"{"title":"Find the cat","reward":5}"#).await;
    get(&app, "/quests/2").await.json()["title"] == "Find the cat"
    get(&app, "/quests").await.json().as_array().unwrap().len() == 2

#[tokio::test]
finishing_and_summary
    let app = app().await;
    post_json(&app, "/quests", r#"{"title":"a","reward":10}"#).await;
    post_json(&app, "/quests", r#"{"title":"b","reward":20}"#).await;
    let r = send(&app, "POST", "/quests/1/finish", &[], "").await;
    r.status == StatusCode::OK
    r.json()["done"] == true
    get(&app, "/quests?done=false").await.json()[0]["title"] == "b"
    get(&app, "/summary").await.json() == json!({"open": 1, "done": 1, "gold_paid": 10, "gold_waiting": 20})

#[tokio::test]
errors
    let app = app().await;
    let r = post_json(&app, "/quests", r#"{"title":" ","reward":10}"#).await;
    r.status == StatusCode::UNPROCESSABLE_ENTITY
    r.json() == json!({"error": "title can't be empty"})
    let r = post_json(&app, "/quests", r#"{"title":"x","reward":0}"#).await;
    r.status == StatusCode::UNPROCESSABLE_ENTITY
    let r = get(&app, "/quests/7").await;
    r.status == StatusCode::NOT_FOUND
    r.json() == json!({"error": "quest 7 not found"})
    post_json(&app, "/quests", r#"{"title":"a","reward":10}"#).await;
    send(&app, "POST", "/quests/1/finish", &[], "").await;
    let r = send(&app, "POST", "/quests/1/finish", &[], "").await;
    r.status == StatusCode::CONFLICT
    r.json() == json!({"error": "quest 1 is already done"})

#[tokio::test]
database_errors_stay_secret
    let r = AppError::Db(sqlx::Error::Protocol("table quests at C:/secret/db".into())).into_response();
    r.status() == StatusCode::INTERNAL_SERVER_ERROR
    let body = axum::body::to_bytes(r.into_body(), 1024).await.unwrap();
    body == r#"{"error":"internal error"}"#
```

## Hints

- `let status = match &self { AppError::Board(BoardError::EmptyTitle | BoardError::BadReward(_)) => StatusCode::UNPROCESSABLE_ENTITY, ... };`
- The text: `match &self { AppError::Db(_) => "internal error".to_string(), other => other.to_string() }`
- `add` returns `Result<(StatusCode, Json<Quest>), AppError>`. The summary is `Json(Summary::of(&store.list(None).await?))`.
- `.route("/quests", get(list).post(add))`, and `.with_state(store)` at the end.

## Solution

```diff src/api.rs
     fn into_response(self) -> Response {
-        todo!()
+        let status = match &self {
+            AppError::Board(BoardError::EmptyTitle | BoardError::BadReward(_)) => StatusCode::UNPROCESSABLE_ENTITY,
+            AppError::Board(BoardError::NotFound(_)) => StatusCode::NOT_FOUND,
+            AppError::Board(BoardError::AlreadyDone(_)) => StatusCode::CONFLICT,
+            AppError::Db(_) => StatusCode::INTERNAL_SERVER_ERROR,
+        };
+        let reason = match &self {
+            AppError::Db(_) => "internal error".to_string(),
+            other => other.to_string(),
+        };
+        (status, Json(json!({ "error": reason }))).into_response()
@@
+async fn list(State(store): State<Store>, Query(filter): Query<Filter>) -> Result<Json<Vec<Quest>>, AppError> {
+    Ok(Json(store.list(filter.done).await?))
+}
+
+async fn add(State(store): State<Store>, Json(new): Json<NewQuest>) -> Result<(StatusCode, Json<Quest>), AppError> {
+    Ok((StatusCode::CREATED, Json(store.add(new).await?)))
+}
+
+async fn one(State(store): State<Store>, Path(id): Path<i64>) -> Result<Json<Quest>, AppError> {
+    Ok(Json(store.get(id).await?))
+}
+
+async fn finish(State(store): State<Store>, Path(id): Path<i64>) -> Result<Json<Quest>, AppError> {
+    Ok(Json(store.finish(id).await?))
+}
+
+async fn summary(State(store): State<Store>) -> Result<Json<Summary>, AppError> {
+    Ok(Json(Summary::of(&store.list(None).await?)))
+}
+
 pub fn router(store: Store) -> Router {
-    todo!()
+    Router::new()
+        .route("/health", get(|| async { "ok" }))
+        .route("/quests", get(list).post(add))
+        .route("/quests/{id}", get(one))
+        .route("/quests/{id}/finish", post(finish))
+        .route("/summary", get(summary))
+        .with_state(store)
```

## Quiz

Somebody wants to finish a quest that is already done. Which status fits best?

- [ ] 400 Bad Request
- [ ] 404 Not Found
- [x] 409 Conflict
- [ ] 500

The request is fine, and the quest exists. But it is done already. A 409 says that the request doesn't fit the current state.
