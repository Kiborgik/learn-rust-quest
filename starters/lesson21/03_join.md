---
skill: join! | `join!` waits for several futures at the same time.
crates: tokio
---
# All Hands

> Three people have work to do. They don't need each other, so all three can work at the same time.

One `.await` after the other means one job after the other. `join!` does them at the same time:

```rust
use std::time::Duration;
use tokio::time::{Instant, sleep};

async fn work(ms: u64) -> u64 {
    sleep(Duration::from_millis(ms)).await;
    ms
}

# #[tokio::main]
# async fn main() {
let start = Instant::now();
let sum = work(20).await + work(30).await;
println!("{sum}: one by one, {} ms", start.elapsed().as_millis());

let start = Instant::now();
let (a, b) = tokio::join!(work(20), work(30));
println!("{}: together, {} ms", a + b, start.elapsed().as_millis());
# }
```

The first takes about 50 ms, the second about 30.

- `join!` waits for all of them. They take turns in **your** task, so they can borrow.
- `try_join!` is for functions that return a `Result`. It stops at the first error.
- `spawn` is for work that should run by itself.

## Task

1. `prepare` does one job after the other. Do all three at the same time.
2. `gear_up` runs both checks at the same time. Return armor + boots, or the first error.

## Checks

```checks
use tokio::time::Instant;

#[tokio::test(start_paused = true)]
preparing_is_concurrent
    let start = Instant::now();
    prepare().await == ("sword".into(), "potion".into(), 40)
    start.elapsed().as_secs() == 2

#[tokio::test(start_paused = true)]
gearing_up
    let start = Instant::now();
    gear_up(true, true).await == Ok(15)
    start.elapsed().as_secs() == 3
    gear_up(false, true).await == Err("armor is cracked".to_string())
```

## Hints

- `let (sword, potion, gold) = tokio::join!(forge(), brew(), count_gold());`
- `let (armor, boots) = tokio::try_join!(check_armor(armor_ok), check_boots(boots_ok))?;`

## Solution

```diff src/lib.rs
 pub async fn prepare() -> (String, String, u32) {
-    let sword = forge().await;
-    let potion = brew().await;
-    let gold = count_gold().await;
-    (sword, potion, gold)
+    tokio::join!(forge(), brew(), count_gold())
@@
 pub async fn gear_up(armor_ok: bool, boots_ok: bool) -> Result<u32, String> {
-    todo!()
+    let (armor, boots) = tokio::try_join!(check_armor(armor_ok), check_boots(boots_ok))?;
+    Ok(armor + boots)
```

## Quiz

`join!(a(), b())`: do `a` and `b` run on two threads?

- [ ] yes, always
- [x] no, they take turns in the same task
- [ ] only in release builds
- [ ] only on a PC with several cores

This is the `join` that you wrote in region 20. It helps if the jobs wait. It doesn't help if they calculate.
