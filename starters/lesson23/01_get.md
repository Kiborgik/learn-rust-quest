---
skill: HTTP requests | A `Client` keeps the connection open for the next request.
crates: reqwest tokio
uses: mock.rs
must: Client or ClientBuilder
---
# A Letter from Afar

> Ravens carry messages between the towers. You ask a tower for its message of the day, and then you wait.

With the crate `reqwest` you ask a server. You need **two** `.await`s:

```rust,no_run
# #[tokio::main]
# async fn main() -> Result<(), reqwest::Error> {
let answer = reqwest::get("http://localhost:8000/weather").await?;
println!("{}", answer.status());
let text = answer.text().await?;
println!("{text}");
# Ok(())
# }
```

First you get the status and the headers. The text can be long, so it needs a second `.await`.

If you ask more than once, make one `Client` and keep it. It keeps the connection open, so it is much faster:

```rust,no_run
# #[tokio::main]
# async fn main() -> Result<(), reqwest::Error> {
let client = reqwest::Client::new();
for page in ["weather", "tides"] {
    let text = client.get(format!("http://localhost:8000/{page}")).send().await?.text().await?;
    println!("{text}");
}
# Ok(())
# }
```

The tests start a small server on your own PC. They don't use the internet.

## Task

1. In `fetch_motd`, one `.await` is missing.
2. `fetch_both` asks for `/motd` and `/news` with **one** client and joins them with " | ".

## Checks

```checks
use crate::mock::MockServer;

async fn server() -> MockServer {
    MockServer::start(|req| match req.path.as_str() {
        "/motd" => (200, "Welcome, traveller".into()),
        "/news" => (200, "Dragon spotted".into()),
        _ => (404, "".into()),
    })
    .await
}

#[tokio::test]
motd
    let s = server().await;
    fetch_motd(&s.url).await.unwrap() == "Welcome, traveller"

#[tokio::test]
both
    let s = server().await;
    fetch_both(&s.url).await.unwrap() == "Welcome, traveller | Dragon spotted"
    s.requests().len() == 2

#[tokio::test]
no_server_there
    fetch_motd("http://127.0.0.1:9").await.is_err()
```

## Hints

- "expected `String`, found future" means that you have a future, and not the text yet.
- `let motd = client.get(format!("{base}/motd")).send().await?.text().await?;`
- `Ok(format!("{motd} | {news}"))`

## Solution

```diff src/lib.rs
 pub async fn fetch_motd(base: &str) -> Result<String, reqwest::Error> {
     let response = reqwest::get(format!("{base}/motd")).await?;
-    let body = response.text();
+    let body = response.text().await?;
@@
 pub async fn fetch_both(base: &str) -> Result<String, reqwest::Error> {
-    todo!()
+    let client = reqwest::Client::new();
+    let motd = client.get(format!("{base}/motd")).send().await?.text().await?;
+    let news = client.get(format!("{base}/news")).send().await?.text().await?;
+    Ok(format!("{motd} | {news}"))
```

## Quiz

Why keep one `Client` and not call `reqwest::get` every time?

- [ ] `get` only works once
- [x] it keeps the connections open, so the next request is much faster
- [ ] a `GET` needs a `Client`
- [ ] there is no difference

It takes time to open a connection, with `https` even more. A `Client` does this only once.
