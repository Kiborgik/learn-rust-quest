---
skill: Async closures | `AsyncFnMut` is `FnMut` for code that waits.
uses: clockwork.rs
---
# Try, Try Again

> The first try doesn't always work. So you try again, until it works or until you give up.

A closure can be `async`, too. For a parameter there are three traits: `AsyncFn`, `AsyncFnMut` and `AsyncFnOnce`. The rules are the same as for `Fn`, `FnMut` and `FnOnce`.

```rust
use std::pin::pin;
use std::task::{Context, Waker};

async fn twice(mut job: impl AsyncFnMut(u32) -> u32) -> u32 {
    job(1).await + job(2).await
}

let mut calls = 0;
let sum = twice(async |n| {
    calls += 1;
    n * 10
});
let mut cx = Context::from_waker(Waker::noop());
println!("{:?}", pin!(sum).poll(&mut cx));
println!("{calls} calls");
```

```output
Ready(30)
2 calls
```

An `AsyncFnMut` can change its captured variables, here a counter.

You can use this to try something again. A network call can fail, and the next one often works.

## Task

`retry` calls `attempt` up to `tries` times and returns the first `Ok`. If no call works, return the **last** error. `tries` is at least 1.

## Checks

```checks
succeeds_eventually
    let mut calls = 0;
    let r = block_on(retry(5, async || {
        calls += 1;
        if calls < 3 { Err(format!("try {calls} failed")) } else { Ok(calls * 10) }
    }));
    r == Ok(30)
    calls == 3

gives_up
    let mut calls = 0;
    let r = block_on(retry(2, async || {
        calls += 1;
        Err(format!("try {calls} failed"))
    }));
    r == Err("try 2 failed".to_string())
    calls == 2

first_try
    block_on(retry(3, async || Ok(7))) == Ok(7)
```

## Hints

- `for _ in 0..tries { ... }` with `attempt().await` inside.
- Store the last error: `let mut last = Err(String::new());`
- `match attempt().await { Ok(value) => return Ok(value), error => last = error }`

## Solution

```diff
 async fn retry(tries: u32, mut attempt: impl AsyncFnMut() -> Result<u32, String>) -> Result<u32, String> {
-    todo!()
+    let mut last = Err(String::new());
+    for _ in 0..tries {
+        match attempt().await {
+            Ok(value) => return Ok(value),
+            error => last = error,
+        }
+    }
+    last
```

## Quiz

An async closure counts its own calls. Which trait do you ask for?

- [ ] `AsyncFn`
- [x] `AsyncFnMut`
- [ ] `Fn`
- [ ] `AsyncFnOnce`

The closure changes a captured variable, so it needs `AsyncFnMut`. The rules are the same as for normal closures.
