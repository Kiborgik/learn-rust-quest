---
skill: Crawling | Keep a list of places you know, and visit each one once.
uses: mock.rs towers.rs
crates: reqwest serde serde_json tokio
fight: score 40 eyes
---
# The Thousand-Eyed Raven

> The big raven has forty eyes. "My land has many towers," it says. "Can you find all of them?"

```art
                      ___
                _.-'"     "'-._
              .'  (o) (o)  (o)  '.
     __      /  (o)   (O)   (o)   \      __
    \  '-._ |  (o) (o)   (o)  (o)  | _.-'  /
     \  (o)  '  (o)   (o)  (o)  (o)  ' (o) /
      \ (o) (o)|  (o)  \   /  (o)  |(o)(o)/
       '-.(o)__|   (o)  \ /  (o)   |__(o)'
               \  (o)    V    (o)  /
                '.    (o)   (o)  .'
                  '-._ /|  |\ _.-'
                      / |  | \
                     '""'  '""'
```

Each eye is a tower. If you find a tower, one eye closes. There is no list of towers. But every tower knows the roads to other towers:

```text
GET /towers/1   ->   {"name": "Crooked Mill Tower", "roads": [2, 3, 7]}
```

So go from tower to tower and follow all roads. This is how a search engine reads the web.

## Task

Write `explore`: start at tower 1 and return the names of all towers that you can reach. There are four problems:

- **Circles.** Many roads go back to a tower that you know already.
- **404.** There is no tower with this number. Go on with the next one.
- **503.** The tower is busy. Ask again.
- **401.** Some towers only answer if you send the header `x-guild-seal` with the value `towers::SEAL`.

The log shows how often each of them happened.

## Checks

```checks
#[tokio::test]
the_fight
    let realm = towers::realm().await;
    let found = explore(&realm.url).await.unwrap_or_else(|error| {
        println!("explore returned an error: {error}");
        Vec::new()
    });
    println!("{}", realm.diary());
    println!("You returned {} names.", found.len());
    HP: towers::open_eyes(&found)
```

## Hints

- Two helpers: a list of towers you still have to visit, and a `HashSet` with all numbers you have seen.
- `while let Some(number) = to_visit.pop() { ... }`
- `seen.insert(road)` is true only the first time: `to_visit.extend(tower.roads.into_iter().filter(|road| seen.insert(*road)));`
- One function for one tower: `async fn visit(client: &Client, base: &str, number: u32) -> Result<Option<Tower>, reqwest::Error>`. In a `loop`, `match` the status: a 404 is `None`, after a 503 wait a moment, anything else goes through `error_for_status()?`.

## Solution

```diff src/lib.rs
 mod towers;

+use reqwest::{Client, StatusCode};
 use serde::Deserialize;
+use std::collections::HashSet;
+use std::time::Duration;
@@
 pub struct Tower {
     pub name: String,
     pub roads: Vec<u32>,
 }

+async fn visit(client: &Client, base: &str, number: u32) -> Result<Option<Tower>, reqwest::Error> {
+    loop {
+        let ask = client.get(format!("{base}/towers/{number}")).header("x-guild-seal", towers::SEAL);
+        let answer = ask.send().await?;
+        match answer.status() {
+            StatusCode::NOT_FOUND => return Ok(None),
+            StatusCode::SERVICE_UNAVAILABLE => tokio::time::sleep(Duration::from_millis(5)).await,
+            _ => return Ok(Some(answer.error_for_status()?.json().await?)),
+        }
+    }
+}
+
 pub async fn explore(base: &str) -> Result<Vec<String>, reqwest::Error> {
-    let tower: Tower = reqwest::get(format!("{base}/towers/1")).await?.json().await?;
-    Ok(vec![tower.name])
+    let client = Client::new();
+    let mut names = Vec::new();
+    let mut seen = HashSet::from([1]);
+    let mut to_visit = vec![1];
+    while let Some(number) = to_visit.pop() {
+        if let Some(tower) = visit(&client, base, number).await? {
+            names.push(tower.name);
+            to_visit.extend(tower.roads.into_iter().filter(|road| seen.insert(*road)));
+        }
+    }
+    Ok(names)
```

## Quiz

Your crawler works. What should it do on the real web?

- [ ] nothing special, because the web is public
- [x] make pauses, use a limit, and follow the rules in `robots.txt`
- [ ] make a new `Client` for every page
- [ ] send as many requests at the same time as possible

If you ask very fast, a server thinks that you attack it. So wait between two requests.
