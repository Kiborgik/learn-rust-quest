---
skill: Listeners | A listener waits at an address: `127.0.0.1` is only your PC.
open: src/main.rs
crates: axum tokio
---
# Raise the Flag

> Your server is ready, but only tests used it until now. Today the first real guest comes in.

A real server needs a **listener**. It waits for connections at an address:

```rust,no_run
use axum::Router;
use axum::routing::get;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let app: Router = Router::new().route("/", get(|| async { "hi" }));
    let listener = TcpListener::bind("127.0.0.1:8080").await?;
    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            tokio::signal::ctrl_c().await.unwrap();
        })
        .await
}
```

- `127.0.0.1` is your own PC. `8080` is the **port**.
- `with_graceful_shutdown` takes a future. When this future is ready, the server takes no new requests, finishes the old ones, and stops.

Port `0` means "any free port". The tests use it, so two tests never need the same port.

## Task

Write `run`: serve `app()` on the listener until `stop` is ready.

Then try it yourself! In the folder `exercises`, run `cargo run -p l24_06b_serve` and open the address in your browser.

## Checks

```checks
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::oneshot;
use tokio::time::timeout;

const SOON: Duration = Duration::from_secs(5);

async fn ask(address: &str) -> String {
    let mut line = TcpStream::connect(address).await.unwrap();
    line.write_all(b"GET / HTTP/1.1\r\nhost: harbor\r\nconnection: close\r\n\r\n").await.unwrap();
    let mut answer = String::new();
    line.read_to_string(&mut answer).await.expect("the server closed the connection");
    answer
}

#[tokio::test]
opens_and_closes
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let (rope, bell) = oneshot::channel::<()>();
    let harbor = tokio::spawn(run(listener, async { bell.await.unwrap() }));
    let answer = timeout(SOON, ask(&address)).await.expect("the server doesn't answer");
    answer.starts_with("HTTP/1.1 200")
    answer.contains("The harbor is open")
    rope.send(()).unwrap();
    timeout(SOON, harbor).await.expect("the server doesn't stop").unwrap().is_ok()
```

## Hints

- `axum::serve(listener, app())`
- `.with_graceful_shutdown(stop).await`

## Solution

```diff src/main.rs
 async fn run(listener: TcpListener, stop: impl Future<Output = ()> + Send + 'static) -> std::io::Result<()> {
-    todo!()
+    axum::serve(listener, app()).with_graceful_shutdown(stop).await
```

## Quiz

You start your server on `0.0.0.0` and not on `127.0.0.1`. What changes?

- [ ] nothing, it's the same
- [x] everybody in your network can reach it
- [ ] it gets faster
- [ ] it only works with `https`

This is good for a real server. For a test, use `127.0.0.1`, so that only your own PC can reach it.
