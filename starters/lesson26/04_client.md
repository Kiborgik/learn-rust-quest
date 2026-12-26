---
skill: Shared types | If client and server share types, the compiler checks both.
package: guildboard
stage: 4
open: src/client.rs
uses: board.rs
crates: reqwest
must: timeout
---
# A Client for the Board

> Your API works. But nobody wants to write HTTP requests by hand. So you write a client for it.

With the **client** you write `client.finish(3).await?` and get a `Quest`. You don't see addresses or status codes.

The client and the server use the **same** types from your domain. If you rename a field, the compiler checks both sides.

The server sends errors as JSON: `{"error": "quest 9 not found"}`. The function `check` turns them into a `ClientError`. It is ready:

```rust,ignore
let answer = self.http.get(url).send().await?;
Ok(check(answer).await?.json().await?)
```

The tests start your real server on a free port.

## Task

In `src/client.rs`, give `GuildClient` its fields and write its methods: `new`, `list`, `add`, `get`, `finish` and `summary`. There is one method for each route. Each request has a `timeout` of 5 seconds.

## Checks

```checks
mod board;

use board::open_board;
use client::{ClientError, GuildClient};
use domain::Quest;

#[tokio::test]
round_trip
    let c = GuildClient::new(&open_board().await);
    let q = c.add("Slay the slime", 50).await.unwrap();
    q == Quest { id: 1, title: "Slay the slime".into(), reward: 50, done: false }
    c.add("Find the cat", 5).await.unwrap();
    c.get(2).await.unwrap().title == "Find the cat"
    c.finish(1).await.unwrap().done
    c.list(None).await.unwrap().len() == 2
    c.list(Some(true)).await.unwrap()[0].id == 1
    c.list(Some(false)).await.unwrap()[0].id == 2
    let s = c.summary().await.unwrap();
    (s.open, s.done, s.gold_paid) == (1, 1, 50)

#[tokio::test]
api_errors_come_back_typed
    let c = GuildClient::new(&open_board().await);
    let err = c.get(9).await.unwrap_err();
    matches!(&err, ClientError::Api { status: 404, .. })
    err.to_string() == "quest 9 not found (HTTP 404)"
    let err = c.add("x", 0).await.unwrap_err();
    err.to_string() == "reward must be 1..=1000 gold, got 0 (HTTP 422)"

#[tokio::test]
no_server_there
    let c = GuildClient::new("http://127.0.0.1:9");
    matches!(c.summary().await, Err(ClientError::Http(_)))
```

## Hints

- `pub struct GuildClient { http: reqwest::Client, base: String }`
- `reqwest::Client::builder().timeout(Duration::from_secs(5)).build().unwrap()`
- `add`: `.post(...).json(&NewQuest { title: title.to_string(), reward })`
- `list`: only if there is a filter, `ask = ask.query(&[("done", done)]);`

## Solution

```diff src/client.rs
-pub struct GuildClient {}
+pub struct GuildClient {
+    http: reqwest::Client,
+    base: String,
+}
@@
     pub fn new(base: &str) -> GuildClient {
-        todo!()
+        let http = reqwest::Client::builder().timeout(Duration::from_secs(5)).build().unwrap();
+        GuildClient { http, base: base.to_string() }
@@
     pub async fn list(&self, done: Option<bool>) -> Result<Vec<Quest>, ClientError> {
-        todo!()
+        let mut ask = self.http.get(format!("{}/quests", self.base));
+        if let Some(done) = done {
+            ask = ask.query(&[("done", done)]);
+        }
+        Ok(check(ask.send().await?).await?.json().await?)
@@
     pub async fn add(&self, title: &str, reward: i64) -> Result<Quest, ClientError> {
-        todo!()
+        let new = NewQuest { title: title.to_string(), reward };
+        let answer = self.http.post(format!("{}/quests", self.base)).json(&new).send().await?;
+        Ok(check(answer).await?.json().await?)
@@
     pub async fn get(&self, id: i64) -> Result<Quest, ClientError> {
-        todo!()
+        let answer = self.http.get(format!("{}/quests/{id}", self.base)).send().await?;
+        Ok(check(answer).await?.json().await?)
@@
     pub async fn finish(&self, id: i64) -> Result<Quest, ClientError> {
-        todo!()
+        let answer = self.http.post(format!("{}/quests/{id}/finish", self.base)).send().await?;
+        Ok(check(answer).await?.json().await?)
@@
     pub async fn summary(&self) -> Result<Summary, ClientError> {
-        todo!()
+        let answer = self.http.get(format!("{}/summary", self.base)).send().await?;
+        Ok(check(answer).await?.json().await?)
```

## Quiz

Client and server share the type `Quest`. Why is this good?

- [ ] the programs get smaller
- [x] if you change it, the compiler finds every place that doesn't fit anymore
- [ ] the JSON is faster
- [ ] you don't need `serde`

If the server and the client don't fit, the program doesn't compile.
