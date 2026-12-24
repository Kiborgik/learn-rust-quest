# 20 · The Hourglass Desert

Cheat sheet for how async works. You only need the standard library for this.

```rust,ignore
trait Future {
    type Output;
    fn poll(self: Pin<&mut Self>, cx: &mut Context) -> Poll<Self::Output>;
}
```

| Word | What it is |
|---|---|
| future | a value that comes later. It does nothing until you poll it |
| `poll` | asks the future: are you ready? |
| `Ready(value)` | the future is ready, and this is its value |
| `Pending` | the future isn't ready yet, and it will call the waker |
| waker | `wake()` means: poll this future again |
| executor | polls the futures, and sleeps until a waker is called |
| `Pin` | a promise that the value doesn't move in memory anymore |

```rust
use std::pin::Pin;

async fn dig(depth: u32) -> u32 {
    depth * 10
}

async fn trip() -> u32 {
    let job: Pin<Box<dyn Future<Output = u32>>> = Box::pin(async { 5 });
    dig(1).await + job.await
}
# fn main() {
# let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
# assert_eq!(std::pin::pin!(trip()).poll(&mut cx), std::task::Poll::Ready(15));
# }
```

## Good to know

- A future does **nothing** until you poll it or `await` it.
- If you drop a future, its work stops.
- Different futures in one list need `Pin<Box<dyn Future<Output = T>>>`.
- Use async if many jobs wait. Use threads or `rayon` if many cores calculate.

## How a runtime works

1. A task is a future in a `Box`, together with a waker.
2. A queue has all tasks that can go on.
3. The loop takes a task from the queue and polls it once.
4. The waker puts the task back into the queue.

## If you know another language

| There | In Rust |
|---|---|
| a `Promise` in JavaScript starts at once | a future waits until you poll it |
| the event loop is built in | you choose a runtime: `tokio`, `smol`... |
| `async () => {}` | `async \|\| {}` |
