# 21 · The Courier Guild

Cheat sheet for `tokio`, the runtime that most async programs use.

```toml
[dependencies]
tokio = { version = "1", features = ["full"] }
```

```rust
use std::time::Duration;
use tokio::time::sleep;

#[tokio::main]
async fn main() {
    let scout = tokio::spawn(async {
        sleep(Duration::from_millis(1)).await;
        "clear"
    });
    println!("{}", scout.await.unwrap());
}
```

| You want to | Use |
|---|---|
| wait a moment | `sleep(time).await` |
| start a task | `tokio::spawn(async move { ... })` |
| do several things and wait for all | `join!(a, b)`, or `try_join!` with errors |
| take the first result | `select! { x = a => ..., y = b => ... }` |
| stop waiting after some time | `timeout(time, future)` |
| wait for many tasks | `JoinSet` |
| allow only a few at a time | `Semaphore` |
| send messages | `mpsc::channel(size)` |
| send one answer | `oneshot::channel()` |
| tell everybody to stop | `watch::channel(false)` |
| run a long calculation | `spawn_blocking(move \|\| ...)` |

## Three common mistakes

1. **Blocking.** `std::thread::sleep` or a long loop stops the whole worker thread, and every task on it.
2. **A lock during an `.await`.** Lock the value, change it and unlock it. Use `.await` after that.
3. **Borrowing in `spawn`.** A task can live longer than your function. Use `async move` and give it its own data.

## Tests without waiting

`#[tokio::test(start_paused = true)]` uses a fake clock. If all tasks wait, the clock jumps to the next time. So an hour takes no time.

## If you know another language

| There | In `tokio` |
|---|---|
| `Promise.all` | `join!` or `JoinSet` |
| `Promise.race` | `select!` |
| goroutines and channels | `spawn` and `mpsc` |
| `asyncio.wait_for` | `timeout` |
