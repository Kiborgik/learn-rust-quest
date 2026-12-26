---
skill: Typed answers | `.json()` turns an answer into your type.
crates: reqwest serde tokio
uses: mock.rs
---
# Typed Replies

> The towers answer in JSON. You want a `Hero`, and not only text.

You know `serde` from region 15. `.json()` turns the answer into your type:

```rust,no_run
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Weather {
    place: String,
    degrees: i32,
}

# #[tokio::main]
# async fn main() -> Result<(), reqwest::Error> {
let client = reqwest::Client::new();
let here: Weather = client.get("http://localhost:8000/weather/1").send().await?.json().await?;
let all = client.get("http://localhost:8000/weather").send().await?.json::<Vec<Weather>>().await?;
println!("{here:?} {}", all.len());
# Ok(())
# }
```

If the JSON doesn't fit your type, you get an error at once.

## Task

1. `Hero` can't be made from JSON yet.
2. `party` asks for `/party`, a list of heroes. Return the names of all with at least `min_level`.

## Checks

```checks
use crate::mock::MockServer;

const PARTY: &str = r#"[{"name":"Ferris","level":12},{"name":"Corro","level":3},{"name":"Lumi","level":7}]"#;

async fn server() -> MockServer {
    MockServer::start(|req| match req.path.as_str() {
        "/hero" => (200, r#"{"name":"Ferris","level":12,"class":"crab"}"#.into()),
        "/party" => (200, PARTY.into()),
        "/broken" => (200, r#"{"name":"Ferris"}"#.into()),
        _ => (404, "".into()),
    })
    .await
}

#[tokio::test]
one_hero
    let s = server().await;
    let c = reqwest::Client::new();
    hero(&c, &s.url).await.unwrap() == Hero { name: "Ferris".into(), level: 12 }

#[tokio::test]
the_party
    let s = server().await;
    let c = reqwest::Client::new();
    party(&c, &s.url, 5).await.unwrap() == vec!["Ferris", "Lumi"]

#[tokio::test]
bad_json_is_an_error
    let s = server().await;
    let c = reqwest::Client::new();
    let r: Result<Hero, _> = c.get(format!("{}/broken", s.url)).send().await.unwrap().json().await;
    r.is_err()
```

## Hints

- `#[derive(Debug, PartialEq, Deserialize)]`
- `let heroes: Vec<Hero> = client.get(format!("{base}/party")).send().await?.json().await?;`
- `Ok(heroes.into_iter().filter(|hero| hero.level >= min_level).map(|hero| hero.name).collect())`

## Solution

```diff src/lib.rs
 pub mod mock;

 use serde::Deserialize;

-#[derive(Debug, PartialEq)]
+#[derive(Debug, PartialEq, Deserialize)]
@@
 pub async fn party(client: &reqwest::Client, base: &str, min_level: u32) -> Result<Vec<String>, reqwest::Error> {
-    todo!()
+    let heroes: Vec<Hero> = client.get(format!("{base}/party")).send().await?.json().await?;
+    Ok(heroes.into_iter().filter(|hero| hero.level >= min_level).map(|hero| hero.name).collect())
```

## Quiz

The server adds a new field `class` to its answer. Your struct doesn't have it. What happens?

- [ ] you get an error
- [x] nothing, it is ignored
- [ ] it panics
- [ ] it's kept in a map

So a server can add new fields without a problem. But if a field is **missing**, you get an error.
