---
skill: Joining futures | Two futures take turns on one thread while they wait.
uses: clockwork.rs
---
# Two at Once

> You have two workers, but only one thread. They take turns, so both jobs get done.

`.await` waits for **one** future. To run two futures on one thread, you poll them in turns. `join` does this, and you can write it yourself.

Its `poll` works like this:

- If `a` isn't ready yet, poll it. If it is ready now, store the value.
- Do the same with `b`.
- If both values are there, return `Ready`. If not, return `Pending`.

Don't poll a future again after it was ready. So there is an `Option` for each value.

You need two methods: `this.a.as_mut().poll(cx)` polls a pinned box, and `take()` gets a value out of an `Option`:

```rust
let mut slot = Some(5);
let value = slot.take();
println!("{value:?} {slot:?}");
```

```output
Some(5) None
```

If one thread works on many jobs in turns, this is called **concurrency**. If many cores work at the same moment, this is called **parallelism**. A server mostly waits. So one thread can serve thousands of guests.

## Task

Write `poll` for `Join`. The test checks that the two workers really take turns.

## Checks

```checks
takes_turns
    let log = Arc::new(Mutex::new(Vec::new()));
    let result = block_on(join(worker("a", 3, log.clone()), worker("b", 2, log.clone())));
    result == (30, 20)
    *log.lock().unwrap() == vec!["a1", "b1", "a2", "b2", "a3"]

instant
    block_on(join(async { 1 }, async { "x" })) == (1, "x")
```

## Hints

- `if this.a_out.is_none() && let Poll::Ready(value) = this.a.as_mut().poll(cx) { this.a_out = Some(value); }`
- The same for `b`.
- `if this.a_out.is_some() && this.b_out.is_some() { Poll::Ready((this.a_out.take().unwrap(), this.b_out.take().unwrap())) } else { Poll::Pending }`

## Solution

```diff
     fn poll(self: Pin<&mut Self>, cx: &mut Context) -> Poll<Self::Output> {
         let this = self.get_mut();
-        todo!()
+        if this.a_out.is_none()
+            && let Poll::Ready(value) = this.a.as_mut().poll(cx)
+        {
+            this.a_out = Some(value);
+        }
+        if this.b_out.is_none()
+            && let Poll::Ready(value) = this.b.as_mut().poll(cx)
+        {
+            this.b_out = Some(value);
+        }
+        if this.a_out.is_some() && this.b_out.is_some() {
+            Poll::Ready((this.a_out.take().unwrap(), this.b_out.take().unwrap()))
+        } else {
+            Poll::Pending
+        }
```

## Quiz

`join` runs on one thread. So what is it?

- [ ] both jobs run at the very same moment
- [x] the jobs take turns, and each goes on while the other one waits
- [ ] the second one starts when the first is done
- [ ] the compiler puts each job on its own core

This works well if the jobs wait for a network or a clock. For a lot of math you need several cores.
