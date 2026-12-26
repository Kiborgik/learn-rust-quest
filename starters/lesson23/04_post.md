---
skill: POST | `.json(&value)` sends your value as JSON.
crates: reqwest serde serde_json tokio
uses: mock.rs
---
# Send a Raven

> A new hero wants to join. You send the data, and you get back a number.

With `GET` you ask for something. With `POST` you send something. `.json(&value)` turns your value into JSON:

```rust,no_run
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
struct Order {
    potion: String,
    bottles: u32,
}

#[derive(Deserialize)]
struct Receipt {
    price: u32,
}

# #[tokio::main]
# async fn main() -> Result<(), reqwest::Error> {
# let client = reqwest::Client::new();
let order = Order { potion: "Red".into(), bottles: 3 };
let receipt: Receipt = client.post("http://localhost:8000/orders").json(&order).send().await?.json().await?;
println!("{} gold", receipt.price);
# Ok(())
# }
```

The same goes for `.put()`, `.patch()` and `.delete()`.

## Task

`register` sends the `hero` as JSON to `/heroes` with a `POST`. The answer is `{"id": 7}`. Return the id.

## Checks

```checks
use crate::mock::MockServer;

#[tokio::test]
registering
    let s = MockServer::start(|req| {
        let v: serde_json::Value = serde_json::from_str(&req.body).unwrap_or_default();
        if req.method == "POST" && v["name"] == "Ferris" && v["level"] == 3 {
            (201, r#"{"id": 7}"#.into())
        } else {
            (400, r#"{"error": "bad hero"}"#.into())
        }
    })
    .await;
    let c = reqwest::Client::new();
    let id = register(&c, &s.url, &NewHero { name: "Ferris".into(), level: 3 }).await.unwrap();
    id == 7
    let req = &s.requests()[0];
    req.path == "/heroes"
    req.headers["content-type"] == "application/json"
```

## Hints

- `client.post(format!("{base}/heroes")).json(hero).send().await?`
- `let created: Created = answer.json().await?;` and `Ok(created.id)`

## Solution

```diff src/lib.rs
 pub async fn register(client: &reqwest::Client, base: &str, hero: &NewHero) -> Result<u32, reqwest::Error> {
-    todo!()
+    let answer = client.post(format!("{base}/heroes")).json(hero).send().await?;
+    let created: Created = answer.json().await?;
+    Ok(created.id)
```

## Quiz

There are two `.json` here. What does the one **before** `.send()` do?

- [ ] it reads the answer
- [x] it turns your value into JSON and puts it into the request
- [ ] it checks if the JSON is valid
- [ ] it asks the server for JSON

Before `send` it writes the request. After `send` it reads the answer. It also sets the header `content-type`, and many servers need this.
