---
skill: Wrapping a future | A future in a future can count, log or stop it.
uses: clockwork.rs
---
# Not Forever

> The guide waits for your friend. But he doesn't wait forever.

You can put a future into another future and add something to it. This one counts how often it was polled:

```rust
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

struct Counted<F> {
    inner: Pin<Box<F>>,
    polls: u32,
}

impl<F: Future> Future for Counted<F> {
    type Output = (F::Output, u32);

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context) -> Poll<Self::Output> {
        self.polls += 1;
        match self.inner.as_mut().poll(cx) {
            Poll::Ready(value) => Poll::Ready((value, self.polls)),
            Poll::Pending => Poll::Pending,
        }
    }
}

let mut job = Counted { inner: Box::pin(async { "done" }), polls: 0 };
let mut cx = Context::from_waker(Waker::noop());
println!("{:?}", Pin::new(&mut job).poll(&mut cx));
```

The inner future calls the waker by itself. The outer one only passes `cx` to it.

Async libraries write their timeouts in this way.

## Task

Write `Budget` and the function `with_budget(max, future)`.

- It polls the inner future at most `max` times. `max` is at least 1.
- If the future is ready in time, the result is `Some(value)`.
- If it isn't ready after the last poll, the result is `None`, at once.

## Checks

```checks
use std::pin::pin;
use std::task::Waker;

in_time
    block_on(with_budget(3, dig(2))) == Some(20)
    block_on(with_budget(1, dig(0))) == Some(0)

too_late
    block_on(with_budget(3, dig(5))) == None

gives_up_at_once
    let mut cx = Context::from_waker(Waker::noop());
    let mut budget = pin!(with_budget(2, dig(9)));
    budget.as_mut().poll(&mut cx).is_pending()
    budget.as_mut().poll(&mut cx) == Poll::Ready(None)
```

## Hints

- `struct Budget<F> { inner: Pin<Box<F>>, left: u32 }`
- `fn with_budget<F: Future>(max: u32, future: F) -> Budget<F> { Budget { inner: Box::pin(future), left: max } }`
- The output is `Option<F::Output>`. Subtract 1 from `left`, then `match`: `Poll::Ready(value) => Poll::Ready(Some(value))`
- `Poll::Pending if self.left == 0 => Poll::Ready(None)`

## Solution

```diff
+struct Budget<F> {
+    inner: Pin<Box<F>>,
+    left: u32,
+}
+
+fn with_budget<F: Future>(max: u32, future: F) -> Budget<F> {
+    Budget { inner: Box::pin(future), left: max }
+}
+
+impl<F: Future> Future for Budget<F> {
+    type Output = Option<F::Output>;
+
+    fn poll(mut self: Pin<&mut Self>, cx: &mut Context) -> Poll<Self::Output> {
+        self.left -= 1;
+        match self.inner.as_mut().poll(cx) {
+            Poll::Ready(value) => Poll::Ready(Some(value)),
+            Poll::Pending if self.left == 0 => Poll::Ready(None),
+            Poll::Pending => Poll::Pending,
+        }
+    }
+}
+
 fn main() {
```

## Quiz

A timeout gives up on a future. How is the work cancelled?

- [ ] its thread gets killed
- [ ] with an exception
- [x] the future is dropped, and it is never polled again
- [ ] it can't be cancelled

A future only runs when somebody polls it. If you drop it, it stops, and Rust frees everything that it owns.
