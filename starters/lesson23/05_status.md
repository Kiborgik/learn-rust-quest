---
skill: Status codes | A 404 is an `Ok`. Use `error_for_status` to get an `Err`.
crates: reqwest serde tokio
uses: mock.rs
---
# Look at the Status

> The raven is back with a letter. But the letter only says: "Not found." So always look at the status first.

Be careful: for `reqwest`, a 404 or a 500 is **not an error**. The server sent an answer, so you get an `Ok`.

So check the status:

```rust,no_run
use reqwest::StatusCode;

# #[tokio::main]
# async fn main() -> Result<(), reqwest::Error> {
let answer = reqwest::get("http://localhost:8000/map/7").await?;
if answer.status() == StatusCode::NOT_FOUND {
    println!("there is no such map");
    return Ok(());
}
let map = answer.error_for_status()?.text().await?;
println!("{map}");
# Ok(())
# }
```

- `error_for_status()` turns every 4xx and 5xx into an `Err`.
- "Not found" is often not an error. It only means that there is nothing. Then return an `Option`.

## Task

1. `scroll_text` also returns the text of an error page. Return an error instead.
2. `find_hero` returns `Some(hero)` if the hero is there, `None` after a 404, and an error in all other cases.

## Checks

```checks
use crate::mock::MockServer;

async fn server() -> MockServer {
    MockServer::start(|req| match req.path.as_str() {
        "/scroll" => (200, "ancient words".into()),
        "/cursed" => (500, "internal curse".into()),
        "/heroes/1" => (200, r#"{"name":"Ferris","level":12}"#.into()),
        "/heroes/666" => (503, "the registry is on fire".into()),
        _ => (404, "no such page".into()),
    })
    .await
}

#[tokio::test]
scrolls
    let s = server().await;
    let c = reqwest::Client::new();
    scroll_text(&c, &format!("{}/scroll", s.url)).await.unwrap() == "ancient words"
    let err = scroll_text(&c, &format!("{}/cursed", s.url)).await.unwrap_err();
    err.status() == Some(StatusCode::INTERNAL_SERVER_ERROR)

#[tokio::test]
heroes
    let s = server().await;
    let c = reqwest::Client::new();
    find_hero(&c, &s.url, 1).await.unwrap() == Some(Hero { name: "Ferris".into(), level: 12 })
    find_hero(&c, &s.url, 2).await.unwrap() == None
    find_hero(&c, &s.url, 666).await.is_err()
```

## Hints

- `client.get(url).send().await?.error_for_status()?.text().await`
- `if answer.status() == StatusCode::NOT_FOUND { return Ok(None); }`
- `Ok(Some(answer.error_for_status()?.json().await?))`

## Solution

```diff src/lib.rs
 pub async fn scroll_text(client: &reqwest::Client, url: &str) -> Result<String, reqwest::Error> {
-    client.get(url).send().await?.text().await
+    client.get(url).send().await?.error_for_status()?.text().await
@@
 pub async fn find_hero(client: &reqwest::Client, base: &str, id: u32) -> Result<Option<Hero>, reqwest::Error> {
-    todo!()
+    let answer = client.get(format!("{base}/heroes/{id}")).send().await?;
+    if answer.status() == StatusCode::NOT_FOUND {
+        return Ok(None);
+    }
+    Ok(Some(answer.error_for_status()?.json().await?))
```

## Quiz

The server answers with a 500. What does `client.get(url).send().await` return?

- [ ] an `Err`
- [x] an `Ok`, and the answer in it has the status 500
- [ ] it panics
- [ ] `Ok(None)`

An `Err` from `send` means there was no answer at all: no connection, or it took too long.
