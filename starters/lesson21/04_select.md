---
skill: select! | `select!` takes the first result and drops the others.
crates: tokio
---
# Who Is First?

> Two riders race, and you want to know who comes first. And you ask the oracle, but you don't want to wait too long.

There are two ways to stop waiting:

```rust
use std::time::Duration;
use tokio::time::{sleep, timeout};

async fn ride(name: &str, ms: u64) -> &str {
    sleep(Duration::from_millis(ms)).await;
    name
}

# #[tokio::main]
# async fn main() {
let slow = timeout(Duration::from_millis(5), ride("snail", 900)).await;
println!("gave up: {}", slow.is_err());

let first = tokio::select! {
    name = ride("red", 900) => name,
    name = ride("blue", 1) => name,
};
println!("{first} wins");
# }
```

- `timeout` gives you `Ok(value)`, or an `Err` if it takes too long.
- `select!` takes the result that is ready first.

All other futures are **dropped**. They are never polled again, so they stop at their last `.await`. Their work is only half done then.

## Task

1. `ask_with_patience`: the answer, or `Err("the oracle is silent")` after `patience` seconds.
2. `race`: the name of the first rider.

## Checks

```checks
use tokio::time::Instant;

#[tokio::test(start_paused = true)]
waiting_has_a_limit
    ask_with_patience(1, 5).await == Ok("yes".to_string())
    let start = Instant::now();
    ask_with_patience(60, 5).await == Err("the oracle is silent")
    start.elapsed().as_secs() == 5

#[tokio::test(start_paused = true)]
the_faster_one_wins
    race(3, 2).await == "blue"
    let start = Instant::now();
    race(1, 100).await == "red"
    start.elapsed().as_secs() == 1
```

## Hints

- `timeout(Duration::from_secs(patience), oracle(delay)).await`
- Turn its error into yours: `.map_err(|_| "the oracle is silent")`
- `tokio::select! { red = ride("red", red_secs) => red, blue = ride("blue", blue_secs) => blue }`

## Solution

```diff src/lib.rs
 pub async fn ask_with_patience(delay: u64, patience: u64) -> Result<String, &'static str> {
-    todo!()
+    timeout(Duration::from_secs(patience), oracle(delay)).await.map_err(|_| "the oracle is silent")
@@
 pub async fn race(red_secs: u64, blue_secs: u64) -> &'static str {
-    todo!()
+    tokio::select! {
+        red = ride("red", red_secs) => red,
+        blue = ride("blue", blue_secs) => blue,
+    }
```

## Quiz

One future in a `select!` is ready. What happens to the other ones?

- [ ] they go on in the background
- [x] they are dropped, so their work stops
- [ ] they panic
- [ ] they run after the first one

So don't use `select!` for work that has to finish, like writing a file. Start a task for it.
