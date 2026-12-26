---
skill: Semaphore | A `Semaphore` allows only a few jobs at the same time.
crates: tokio
---
# Three Horses

> You have a hundred parcels and a hundred riders, but only three horses. So only three riders can be on the road at the same time.

You can start a thousand tasks. But a server often allows only a few requests at the same time. For this there is the `Semaphore`. It is like a box with a few tokens:

```rust
use std::sync::Arc;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

# #[tokio::main]
# async fn main() {
let tokens = Arc::new(Semaphore::new(2));
let mut guests = JoinSet::new();
for n in 1..=5 {
    let tokens = tokens.clone();
    guests.spawn(async move {
        let _token = tokens.acquire().await.unwrap();
        n * 10
    });
}
while let Some(done) = guests.join_next().await {
    println!("{}", done.unwrap());
}
# }
```

- `acquire` waits until a token is free. The token goes back into the box when Rust drops `_token`. So it needs a name. With only `_`, Rust drops it at once.
- A `JoinSet` holds many tasks. `join_next` gives you the next task that is **ready**, and `None` if there are no more tasks. `join_all` waits for all of them.
- If you drop the set, all its tasks stop.

## Task

1. `deliver_all` sends all riders at once. But only `horses` riders can be on the road at the same time.
2. `fastest` sends all riders and returns the first parcel that arrives. The other riders can stop.

## Checks

```checks
use tokio::time::Instant;

#[tokio::test(start_paused = true)]
three_horses_ride_twice
    let start = Instant::now();
    deliver_all((1..=6).map(|parcel| (parcel, 1)).collect(), 3).await.len() == 6
    start.elapsed().as_secs() == 2 * 3600

#[tokio::test(start_paused = true)]
one_horse_goes_one_by_one
    let start = Instant::now();
    deliver_all(vec![(1, 5), (2, 1)], 1).await == [1, 2]
    start.elapsed().as_secs() == 6 * 3600

#[tokio::test(start_paused = true)]
in_the_order_they_arrive
    deliver_all(vec![(1, 5), (2, 1), (3, 3)], 3).await == [2, 3, 1]

#[tokio::test(start_paused = true)]
the_fastest_rider
    let start = Instant::now();
    fastest(vec![(1, 9), (2, 4), (3, 6)]).await == Some(2)
    start.elapsed().as_secs() == 4 * 3600
    fastest(vec![]).await == None
```

## Hints

- `let stable = Arc::new(Semaphore::new(horses));` before the loop, and a clone for each rider.
- `riders.spawn(async move { let _horse = stable.acquire().await.unwrap(); deliver(parcel, hours).await });`
- In `fastest`: `riders.join_next().await.map(|first| first.unwrap())`. When the function ends, the set is dropped.

## Solution

```diff src/lib.rs
+use std::sync::Arc;
 use std::time::Duration;
+use tokio::sync::Semaphore;
@@
 pub async fn deliver_all(parcels: Vec<(u32, u32)>, horses: usize) -> Vec<u32> {
+    let stable = Arc::new(Semaphore::new(horses));
     let mut riders = JoinSet::new();
     for (parcel, hours) in parcels {
-        riders.spawn(deliver(parcel, hours));
+        let stable = stable.clone();
+        riders.spawn(async move {
+            let _horse = stable.acquire().await.unwrap();
+            deliver(parcel, hours).await
+        });
@@
 pub async fn fastest(parcels: Vec<(u32, u32)>) -> Option<u32> {
-    todo!()
+    let mut riders = JoinSet::new();
+    for (parcel, hours) in parcels {
+        riders.spawn(deliver(parcel, hours));
+    }
+    riders.join_next().await.map(|first| first.unwrap())
```

## Quiz

You write `let _ = tokens.acquire().await.unwrap();`. How many tasks can run at the same time?

- [ ] as many as there are tokens
- [x] all of them, because the token goes back at once
- [ ] none
- [ ] one

`_` keeps nothing. With `_token` you keep the token until the end of the block.
