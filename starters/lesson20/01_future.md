---
skill: Futures | `poll` asks "are you ready?" The waker says when to ask again.
uses: clockwork.rs
---
# Not Ready Yet

> In the desert, nothing is ready at once. You ask, and you get the answer later.

A **future** is a value that you get later. `Future` is a trait with one method, `poll`. It asks: "Are you ready?"

The answer is `Poll::Ready(value)`, or `Poll::Pending` for "not yet". This door opens when you knock the second time:

```rust
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

struct Door {
    knocked: bool,
}

impl Future for Door {
    type Output = &'static str;

    fn poll(self: Pin<&mut Self>, cx: &mut Context) -> Poll<&'static str> {
        let door = self.get_mut();
        if door.knocked {
            return Poll::Ready("come in");
        }
        door.knocked = true;
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}

let mut door = Door { knocked: false };
let mut cx = Context::from_waker(Waker::noop());
println!("{:?}", Pin::new(&mut door).poll(&mut cx));
println!("{:?}", Pin::new(&mut door).poll(&mut cx));
```

After a `Pending`, the future has to say when it is worth asking again. For this it calls the **waker**, which is in `cx`. This door calls it at once. A real future waits for a clock or for the network, and calls the waker then.

You learn about `Pin` in another quest. For now, `self.get_mut()` gives you a normal `&mut`.

In `clockwork.rs` there is a small function `block_on`. It calls `poll`, sleeps until somebody calls the waker, and then calls `poll` again.

## Task

Write `poll` for `Countdown`.

- Every call adds 1 to `polls`.
- If `left` is above 0: subtract 1, call the waker, and return `Pending`.
- If `left` is 0: return `Ready("liftoff")`.

## Checks

```checks
use std::task::Waker;

counts_down
    block_on(Countdown { left: 3, polls: 0 }) == "liftoff"
    block_on(Countdown { left: 0, polls: 0 }) == "liftoff"

one_step_per_poll
    let mut countdown = Countdown { left: 2, polls: 0 };
    let mut cx = Context::from_waker(Waker::noop());
    Pin::new(&mut countdown).poll(&mut cx).is_pending()
    Pin::new(&mut countdown).poll(&mut cx).is_pending()
    Pin::new(&mut countdown).poll(&mut cx) == Poll::Ready("liftoff")
    (countdown.left, countdown.polls) == (0, 3)
```

## Hints

- `let this = self.get_mut(); this.polls += 1;`
- `if this.left == 0 { return Poll::Ready("liftoff"); }`
- `this.left -= 1; cx.waker().wake_by_ref(); Poll::Pending`

## Solution

```diff
     fn poll(self: Pin<&mut Self>, cx: &mut Context) -> Poll<&'static str> {
-        todo!()
+        let this = self.get_mut();
+        this.polls += 1;
+        if this.left == 0 {
+            return Poll::Ready("liftoff");
+        }
+        this.left -= 1;
+        cx.waker().wake_by_ref();
+        Poll::Pending
```

## Quiz

A future returns `Pending`, but it never calls the waker. What happens?

- [ ] it is polled again after one second
- [x] maybe it is never polled again, and the program waits forever
- [ ] it panics
- [ ] it doesn't compile

The runtime sleeps until somebody calls the waker. So waiting costs nothing. But if you forget the call, it sleeps forever.
