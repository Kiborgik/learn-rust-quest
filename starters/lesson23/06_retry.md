---
skill: Timeouts and retries | Wait longer after every try, and repeat only safe requests.
crates: reqwest tokio
uses: mock.rs
---
# Patience and Persistence

> Some towers are slow, and some are busy. So sometimes you have to ask again, and sometimes you have to stop.

A good client does two things. First: it never waits forever.

```rust,no_run
use std::time::Duration;

# #[tokio::main]
# async fn main() -> Result<(), reqwest::Error> {
let client = reqwest::Client::builder().timeout(Duration::from_secs(5)).build()?;
match client.get("http://localhost:8000/slow").send().await {
    Err(error) if error.is_timeout() => println!("too slow"),
    Err(error) => println!("no answer: {error}"),
    Ok(answer) => println!("{}", answer.status()),
}
# Ok(())
# }
```

Second: it tries again. A 503 means "I am busy now". Wait a moment and ask again. Wait **longer** each time, so that the server gets time to work.

But only repeat a request if this is safe. A `GET` is safe. A payment is not.

## Task

1. `impatient_client` gives up after 300 ms.
2. `fetch_with_retry` asks up to `attempts` times. `attempts` is at least 1. After a 503 it waits 50 ms, then 100, then 150 and so on. After any other status it doesn't try again. A 503 on the last try is an error.

## Checks

```checks
use crate::mock::MockServer;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

#[tokio::test]
times_out
    let s = MockServer::start_with_delay(Duration::from_secs(3), |_| (200, "late".into())).await;
    let err = impatient_client().get(&s.url).send().await.unwrap_err();
    assert!(err.is_timeout(), "{err}");

#[tokio::test]
retries_until_it_works
    let calls = Arc::new(AtomicU32::new(0));
    let c2 = calls.clone();
    let s = MockServer::start(move |_| {
        if c2.fetch_add(1, Ordering::SeqCst) < 2 { (503, "busy".into()) } else { (200, "finally".into()) }
    })
    .await;
    let start = std::time::Instant::now();
    let body = fetch_with_retry(&reqwest::Client::new(), &s.url, 5).await.unwrap();
    body == "finally"
    calls.load(Ordering::SeqCst) == 3
    start.elapsed().as_millis() >= 150

#[tokio::test]
gives_up
    let s = MockServer::start(|_| (503, "busy".into())).await;
    let err = fetch_with_retry(&reqwest::Client::new(), &s.url, 2).await.unwrap_err();
    err.status() == Some(StatusCode::SERVICE_UNAVAILABLE)
    s.requests().len() == 2

#[tokio::test]
no_retry_on_404
    let s = MockServer::start(|_| (404, "nope".into())).await;
    fetch_with_retry(&reqwest::Client::new(), &s.url, 5).await.is_err()
    s.requests().len() == 1
```

## Hints

- `reqwest::Client::builder().timeout(Duration::from_millis(300)).build().unwrap()`
- `for attempt in 1..=attempts { let answer = client.get(url).send().await?; ... }`
- `if answer.status() == StatusCode::SERVICE_UNAVAILABLE && attempt < attempts { sleep(Duration::from_millis(50 * attempt as u64)).await; continue; }`
- Otherwise `return answer.error_for_status()?.text().await;`, and after the loop `unreachable!()`.

## Solution

```diff src/lib.rs
 pub fn impatient_client() -> reqwest::Client {
-    todo!()
+    reqwest::Client::builder().timeout(Duration::from_millis(300)).build().unwrap()
@@
 pub async fn fetch_with_retry(client: &reqwest::Client, url: &str, attempts: u32) -> Result<String, reqwest::Error> {
-    todo!()
+    for attempt in 1..=attempts {
+        let answer = client.get(url).send().await?;
+        if answer.status() == StatusCode::SERVICE_UNAVAILABLE && attempt < attempts {
+            sleep(Duration::from_millis(50 * u64::from(attempt))).await;
+            continue;
+        }
+        return answer.error_for_status()?.text().await;
+    }
+    unreachable!()
```

## Quiz

Which request can you safely send again without asking?

- [ ] `POST /payments`
- [x] `GET /heroes/1`
- [ ] `POST /orders`
- [ ] any request

A `GET` changes nothing. If you don't get the answer to a payment, the money may be gone already. A second try would take it again.
