# 23 · The Raven Post

Cheat sheet for asking a server with `reqwest`.

```toml
[dependencies]
reqwest = { version = "0.13", features = ["json", "query"] }
tokio = { version = "1", features = ["full"] }
```

```rust,no_run
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Serialize)]
struct NewHero {
    name: String,
}

#[derive(Deserialize)]
struct Hero {
    id: u32,
}

#[tokio::main]
async fn main() -> Result<(), reqwest::Error> {
    let client = reqwest::Client::builder().timeout(Duration::from_secs(5)).build()?;
    let mages: Vec<Hero> = client
        .get("https://guild.example/heroes")
        .query(&[("class", "mage")])
        .bearer_auth("my-key")
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    let hero = NewHero { name: "Ferris".into() };
    let new: Hero = client.post("https://guild.example/heroes").json(&hero).send().await?.json().await?;
    println!("{} mages, new id {}", mages.len(), new.id);
    Ok(())
}
```

## A good client

| Habit | How |
|---|---|
| one `Client` for everything | it keeps connections open |
| never wait forever | `.timeout(...)` |
| look at the status | `error_for_status()`, or `status()` |
| 404 often means "nothing there" | `Ok(None)` |
| ask again only when it's safe | `GET` on a 503, with a pause. Never a payment |
| types, not raw JSON | `#[derive(Deserialize)]` |
| say what you were doing | `.context("listing heroes")` |

## In tests

Don't use the real internet. Start a small server on your own PC, like `mock.rs` here. The crates `wiremock` and `httpmock` do this, too.

## If you know another language

`fetch(url).then(r => r.json())` is `client.get(url).send().await?.json().await?`, and the result has a type.
