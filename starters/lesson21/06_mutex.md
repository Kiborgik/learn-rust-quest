---
skill: Locks and await | Never hold a `Mutex` during an `.await`.
crates: tokio
must: spawn_blocking
---
# Don't Hold the Lock

> A courier has the key of the vault in his pocket and goes to lunch. Now all others have to wait.

If you keep a lock during an `.await`, all other tasks have to wait. With a `Mutex` from the standard library, this doesn't compile in a `spawn`:

```rust,compile_fail
use std::sync::{Arc, Mutex};
use std::time::Duration;

let vault = Arc::new(Mutex::new(0));
tokio::spawn(async move {
    let mut gold = vault.lock().unwrap();
    tokio::time::sleep(Duration::from_secs(1)).await;
    *gold += 1;
});
```

The solution: first wait, **then** lock the value and change it.

```rust
use std::sync::Mutex;

# #[tokio::main]
# async fn main() {
let vault = Mutex::new(0);
let coins = async { 5 }.await;
*vault.lock().unwrap() += coins;
println!("{}", vault.lock().unwrap());
# }
```

If you really need the lock during an `.await`, use `tokio::sync::Mutex`.

A long calculation has the same problem. It never waits, so other tasks can't run. Give it to another thread with `tokio::task::spawn_blocking(move || ...)`. You can await its handle.

## Task

1. `deposit_all` keeps the lock while it counts coins. Fix it.
2. `heavy_sum` should run `crunch` with `spawn_blocking`.

## Checks

```checks
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
deposits
    deposit_all(vec![5, 10, 1, 4]).await == 20
    deposit_all(vec![]).await == 0

#[tokio::test]
heavy
    heavy_sum(14).await == 42
    heavy_sum(3_000_000).await == crunch(3_000_000)
```

## Hints

- "future cannot be sent between threads safely" means that the guard still exists during an `.await`.
- `let counted = count_coins(a).await; *vault.lock().unwrap() += counted;`
- `tokio::task::spawn_blocking(move || crunch(n)).await.unwrap()`

## Solution

```diff src/lib.rs
 pub async fn deposit_all(amounts: Vec<u32>) -> u32 {
     let vault = Arc::new(Mutex::new(0u32));
     let mut handles = Vec::new();
     for a in amounts {
         let vault = vault.clone();
         handles.push(tokio::spawn(async move {
-            let mut guard = vault.lock().unwrap();
             let counted = count_coins(a).await;
-            *guard += counted;
+            *vault.lock().unwrap() += counted;
@@
 pub async fn heavy_sum(n: u64) -> u64 {
-    todo!()
+    tokio::task::spawn_blocking(move || crunch(n)).await.unwrap()
```

## Quiz

When is the normal `std::sync::Mutex` fine in async code?

- [ ] never
- [x] when you hold it only for a moment, and never during an `.await`
- [ ] only in tests
- [ ] only with `spawn_blocking`

The docs of `tokio` say this, too. For a short change, the normal `Mutex` is the better choice.
