---
skill: Dropping a future | Drop a slow future, and everything in it goes, too.
crates: tokio
uses: storm.rs
fight: score 24 thunder
---
# The Tempest

> A storm is coming. There are twenty-four parcels on your desk. At midnight, the storm takes all parcels that are still there.

```art
             .--```--.   .--~~--.
          .-(         ```        )-.
        .(     \\         //        ).
       (       (@)       (@)          )
        `(          ___             )'
          `-._   .-'   '-.      _.-'
              ~~(  /VVV\  )```~~
                /  /   \  \
               /_ /   / / _\
                 /   /_  /
                /_     / /
                 /    /_/
                /
```

Each parcel that isn't delivered at midnight is one HP. The day has 24 hours, but the test has its own clock, so it is fast. There are three problems:

- **Only four horses.** If you send a fifth rider, there is no horse, and this costs you one HP.
- **Lightning.** Some riders come back with an `Err`. Send them again.
- **Fog.** Some riders never come back. A normal ride takes 3 hours at most. So stop waiting after some time and send the parcel again. Then the horse is free again, too.

The code sends one rider after the other. And it waits forever for the first rider in the fog.

## Task

Write `deliver_all` so that all parcels are delivered by midnight. `storm.ride(parcel).await` is one try. The numbers in `storm.rs` have names: `HOUR` and `HORSES`.

The log tells you what went wrong during the day.

## Checks

```checks
use storm::HOUR;
use tokio::time::timeout;

#[tokio::test(start_paused = true)]
the_fight
    let storm = Arc::new(Storm::default());
    let _ = timeout(24 * HOUR, deliver_all(storm.clone(), 24)).await;
    println!("{}", storm.diary());
    HP: storm.strength(24)
```

## Hints

- Against the fog: `timeout(4 * HOUR, storm.ride(parcel)).await` stops waiting after four hours.
- `Ok(Ok(()))` is the only good result: in time, and no lightning. If you get anything else, try again.
- One task per parcel in a `JoinSet`, and a `Semaphore` with `HORSES` tokens. Each task takes a token first and keeps it until its parcel is delivered.
- `while !matches!(timeout(4 * HOUR, storm.ride(parcel)).await, Ok(Ok(()))) {}` and at the end `riders.join_all().await;`

## Solution

```diff src/lib.rs
 mod storm;

 use std::sync::Arc;
-use storm::Storm;
+use storm::{HORSES, HOUR, Storm};
+use tokio::sync::Semaphore;
+use tokio::task::JoinSet;
+use tokio::time::timeout;

 pub async fn deliver_all(storm: Arc<Storm>, parcels: u32) {
+    let stable = Arc::new(Semaphore::new(HORSES));
+    let mut riders = JoinSet::new();
     for parcel in 1..=parcels {
-        let _ = storm.ride(parcel).await;
+        let (storm, stable) = (storm.clone(), stable.clone());
+        riders.spawn(async move {
+            let _horse = stable.acquire().await.unwrap();
+            while !matches!(timeout(4 * HOUR, storm.ride(parcel)).await, Ok(Ok(()))) {}
+        });
     }
+    riders.join_all().await;
```

## Quiz

A `timeout` stops waiting for a rider. How does the horse get back into the stable?

- [ ] it doesn't, you have to catch it
- [x] the future is dropped, and everything in it, too
- [ ] the `timeout` calls a cleanup function
- [ ] `tokio` restarts the task

The future of the ride owns the horse. If you drop the future, Rust drops the horse, too.
