---
skill: API clients | One struct hides addresses, status codes and JSON.
uses: mock.rs
crates: anyhow reqwest serde serde_json tokio
must: timeout
---
# The Guild Registry

> Everybody in the guild writes their own code for the registry. You write one client that all of them can use.

Don't write addresses and status codes everywhere in your program. Put them into **one** struct:

```rust,no_run
use anyhow::{Context, Result};
use std::time::Duration;

struct Tides {
    base: String,
    client: reqwest::Client,
}

impl Tides {
    fn new(base: &str) -> Result<Tides> {
        let client = reqwest::Client::builder().timeout(Duration::from_secs(2)).build()?;
        Ok(Tides { base: base.to_string(), client })
    }

    async fn next(&self) -> Result<u32> {
        let ask = self.client.get(format!("{}/next", self.base));
        let tide = async { ask.send().await?.error_for_status()?.json().await };
        tide.await.context("asking for the tide")
    }
}
# fn main() { assert!(Tides::new("http://localhost:8000").is_ok()); }
```

The rest of your program only sees numbers and clear errors. It doesn't need to know HTTP.

## Task

| Method | Asks for | Special cases |
|---|---|---|
| `new(base)` | | gives up after 2 seconds |
| `list(class)` | `GET /heroes`, with `?class=...` only if there is one | every error says "listing heroes" |
| `get(id)` | `GET /heroes/7` | a 404 is `None` |
| `create(name, class)` | `POST /heroes` with `{"name", "class"}` | on a 409: "hero Ferris already exists" |

## Checks

```checks
use crate::mock::MockServer;
use std::sync::{Arc, Mutex};

fn hero(id: u32, name: &str, class: &str, level: u32) -> Hero {
    Hero { id, name: name.into(), class: class.into(), level }
}

async fn registry_server() -> MockServer {
    let db = Arc::new(Mutex::new(vec![
        hero(1, "Ferris", "crab", 12),
        hero(2, "Lumi", "mage", 30),
        hero(3, "Corro", "mage", 7),
    ]));
    MockServer::start(move |req| {
        let mut db = db.lock().unwrap();
        let (path, query) = req.path.split_once('?').unwrap_or((&req.path, ""));
        match (req.method.as_str(), path) {
            ("GET", "/heroes") => {
                let class = query.strip_prefix("class=");
                let list: Vec<&Hero> = db.iter().filter(|h| class.is_none_or(|c| h.class == c)).collect();
                (200, serde_json::to_string(&list).unwrap())
            }
            ("GET", p) if p.starts_with("/heroes/") => {
                let id: u32 = p["/heroes/".len()..].parse().unwrap_or(0);
                if id == 500 {
                    return (500, "boom".into());
                }
                match db.iter().find(|h| h.id == id) {
                    Some(h) => (200, serde_json::to_string(h).unwrap()),
                    None => (404, "".into()),
                }
            }
            ("POST", "/heroes") => {
                let v: serde_json::Value = serde_json::from_str(&req.body).unwrap();
                let name = v["name"].as_str().unwrap_or("").to_string();
                if db.iter().any(|h| h.name == name) {
                    return (409, "".into());
                }
                let h = hero(db.len() as u32 + 1, &name, v["class"].as_str().unwrap_or(""), 1);
                db.push(h.clone());
                (201, serde_json::to_string(&h).unwrap())
            }
            _ => (404, "".into()),
        }
    })
    .await
}

#[tokio::test]
listing
    let s = registry_server().await;
    let r = Registry::new(&s.url).unwrap();
    r.list(None).await.unwrap().len() == 3
    let mages: Vec<String> = r.list(Some("mage")).await.unwrap().into_iter().map(|h| h.name).collect();
    mages == vec!["Lumi", "Corro"]
    s.requests()[0].path == "/heroes"
    s.requests()[1].path == "/heroes?class=mage"

#[tokio::test]
getting
    let s = registry_server().await;
    let r = Registry::new(&s.url).unwrap();
    r.get(1).await.unwrap() == Some(hero(1, "Ferris", "crab", 12))
    r.get(99).await.unwrap() == None
    r.get(500).await.is_err()

#[tokio::test]
creating
    let s = registry_server().await;
    let r = Registry::new(&s.url).unwrap();
    r.create("Ada", "bard").await.unwrap() == hero(4, "Ada", "bard", 1)
    r.create("Ferris", "crab").await.unwrap_err().to_string() == "hero Ferris already exists"

#[tokio::test]
errors_say_what_you_did
    let nobody = Registry::new("http://127.0.0.1:9").unwrap();
    let error = nobody.list(None).await.unwrap_err();
    format!("{error:#}").starts_with("listing heroes: ")
    let broken = MockServer::start(|_| (500, "".into())).await;
    let error = Registry::new(&broken.url).unwrap().list(None).await.unwrap_err();
    error.to_string() == "listing heroes"
```

## Hints

- The fields are `base: String` and `client: reqwest::Client`, like above.
- `let mut ask = self.client.get(format!("{}/heroes", self.base)); if let Some(class) = class { ask = ask.query(&[("class", class)]); }`
- `let heroes = async { ask.send().await?.error_for_status()?.json().await };` and then `heroes.await.context("listing heroes")`. So one `context` is enough for every error.
- `.json(&serde_json::json!({ "name": name, "class": class }))` and `if answer.status() == StatusCode::CONFLICT { bail!("hero {name} already exists"); }`

## Solution

```diff src/lib.rs
 mod mock;

-use anyhow::Result;
+use anyhow::{Context, Result, bail};
+use reqwest::StatusCode;
 use serde::{Deserialize, Serialize};
+use std::time::Duration;
@@
-pub struct Registry {}
+pub struct Registry {
+    base: String,
+    client: reqwest::Client,
+}
@@
     pub fn new(base: &str) -> Result<Registry> {
-        todo!()
+        let client = reqwest::Client::builder().timeout(Duration::from_secs(2)).build()?;
+        Ok(Registry { base: base.to_string(), client })
@@
     pub async fn list(&self, class: Option<&str>) -> Result<Vec<Hero>> {
-        todo!()
+        let mut ask = self.client.get(format!("{}/heroes", self.base));
+        if let Some(class) = class {
+            ask = ask.query(&[("class", class)]);
+        }
+        let heroes = async { ask.send().await?.error_for_status()?.json().await };
+        heroes.await.context("listing heroes")
@@
     pub async fn get(&self, id: u32) -> Result<Option<Hero>> {
-        todo!()
+        let answer = self.client.get(format!("{}/heroes/{id}", self.base)).send().await?;
+        if answer.status() == StatusCode::NOT_FOUND {
+            return Ok(None);
+        }
+        Ok(Some(answer.error_for_status()?.json().await?))
@@
     pub async fn create(&self, name: &str, class: &str) -> Result<Hero> {
-        todo!()
+        let wish = serde_json::json!({ "name": name, "class": class });
+        let answer = self.client.post(format!("{}/heroes", self.base)).json(&wish).send().await?;
+        if answer.status() == StatusCode::CONFLICT {
+            bail!("hero {name} already exists");
+        }
+        Ok(answer.error_for_status()?.json().await?)
```

## Quiz

Why is such a client easy to use?

- [ ] it returns the raw answers of the server
- [x] it returns real types and clear errors, and it never waits forever
- [ ] it repeats every request until it works
- [ ] it panics on a 404

Many client crates on crates.io look like this: a struct with a `Client` in it, and methods with good names.
