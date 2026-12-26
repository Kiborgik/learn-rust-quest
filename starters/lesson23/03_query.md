---
skill: Query and headers | `.query()` takes care of spaces and special signs.
crates: reqwest tokio
uses: mock.rs
---
# The Right Questions

> The archive only answers if you send the right key and ask the right question.

Before `.send()` you can add more to the request:

```rust,no_run
# #[tokio::main]
# async fn main() -> Result<(), reqwest::Error> {
# let client = reqwest::Client::new();
let ships = client
    .get("http://localhost:8000/ships")
    .query(&[("harbor", "North Bay"), ("max", "5")])
    .header("x-captain", "Lumi")
    .bearer_auth("my-secret-key")
    .send()
    .await?
    .text()
    .await?;
# println!("{ships}");
# Ok(())
# }
```

This asks for `/ships?harbor=North+Bay&max=5`.

Don't write this text yourself. `query` also works with spaces, `&` and other special characters.

Put keys and tokens into a header, and never into the address. Many servers write all addresses into a log.

## Task

`search` asks for `/heroes` with `class` and `min_level`. The `token` goes into the header `x-guild-token`. Return the text.

## Checks

```checks
use crate::mock::MockServer;

#[tokio::test]
searching
    let s = MockServer::start(|req| {
        if req.headers.get("x-guild-token").map(String::as_str) == Some("s3cret") {
            (200, "found 2 heroes".into())
        } else {
            (401, "who are you?".into())
        }
    })
    .await;
    let c = reqwest::Client::new();
    let body = search(&c, &s.url, "s3cret", "dark elf", 5).await.unwrap();
    body == "found 2 heroes"
    let req = &s.requests()[0];
    req.method == "GET"
    req.path == "/heroes?class=dark+elf&min_level=5"
```

## Hints

- `.query(&[("class", class), ("min_level", &min_level.to_string())])`
- `.header("x-guild-token", token)`
- Then `.send().await?.text().await`

## Solution

```diff src/lib.rs
 ) -> Result<String, reqwest::Error> {
-    todo!()
+    let filter = [("class", class), ("min_level", &min_level.to_string())];
+    let ask = client.get(format!("{base}/heroes")).query(&filter).header("x-guild-token", token);
+    ask.send().await?.text().await
```

## Quiz

Why `.query(...)` and not `format!("{url}?class={class}")`?

- [ ] it's shorter
- [x] a class like "elf & co" would break the address, and `query` takes care of that
- [ ] `format!` can't build an address
- [ ] servers don't accept it

The `&` would start a new parameter. Somebody could also use this to attack your program.
