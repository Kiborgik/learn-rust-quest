---
skill: tokio | `#[tokio::main]` starts the runtime that polls your futures.
open: src/main.rs
crates: tokio
---
# Start the Engine

> You wrote a small runtime in the desert. The Courier Guild uses a big one. It is called `tokio`.

`main` can't be `async` by itself, because something has to poll it. One line starts the runtime:

```rust
use std::time::Duration;
use tokio::time::sleep;

#[tokio::main]
async fn main() {
    sleep(Duration::from_millis(5)).await;
    println!("good morning");
}
```

While one task sleeps with `tokio`, other tasks can work on the same thread.

**Never** use `std::thread::sleep` in async code. It stops the whole thread, and all tasks on it.

Tests can start the runtime, too: `#[tokio::test]`. With `start_paused = true`, the test has its own clock. If all tasks sleep, this clock jumps to the next time. So a test can wait for an hour and is still fast.

## Task

1. Start the runtime for `main`.
2. `brew` blocks the thread. Use the right `sleep`.

## Checks

```checks
use tokio::time::Instant;

#[tokio::test]
brewing
    brew("tea", 0).await == "tea is ready"

#[tokio::test(start_paused = true)]
two_kettles_at_once
    let start = Instant::now();
    let (tea, stew) = tokio::join!(brew("tea", 1), brew("stew", 2));
    (tea.as_str(), stew.as_str()) == ("tea is ready", "stew is ready")
    start.elapsed().as_secs() == 2
```

## Hints

- "`main` function is not allowed to be `async`": put `#[tokio::main]` above it.
- `tokio::time::sleep(Duration::from_secs(secs)).await;`

## Solution

```diff src/main.rs
-use std::thread;
@@
 async fn brew(potion: &str, secs: u64) -> String {
-    thread::sleep(Duration::from_secs(secs));
+    tokio::time::sleep(Duration::from_secs(secs)).await;
@@
+#[tokio::main]
 async fn main() {
```

## Quiz

Why is `std::thread::sleep` a bug in async code?

- [ ] it doesn't compile
- [x] it blocks the thread, and all other tasks on it stop too
- [ ] it sleeps too long
- [ ] it panics

`tokio` runs thousands of tasks on a few threads. If you block one thread, hundreds of tasks have to wait.
