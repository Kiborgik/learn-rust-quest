---
skill: Tasks | `tokio::spawn` starts work that runs by itself.
crates: tokio
---
# Send the Scouts

> The guild sends a scout to every region at the same time. Each scout needs their own map.

`tokio::spawn` starts a **task**: a future that runs by itself, maybe on another core.

```rust
# #[tokio::main]
# async fn main() {
let region = String::from("north");
let scout = tokio::spawn(async move { format!("{region}: clear") });
println!("the scout is on the way");
println!("{}", scout.await.unwrap());
# }
```

- It starts right away, even if you never await it.
- Awaiting the handle gives you the result, or an `Err` if the task panicked.
- A task can live longer than the function that started it. So it can't borrow from this function. Use `async move`, so that the task owns its data. Threads have the same rule.
- A task needs very little memory. You can start ten thousand of them.

## Task

`scout_all` sends a scout to every region at the same time and returns the reports in the order of the regions. The tasks try to borrow. Fix it.

## Checks

```checks
use tokio::time::Instant;

#[tokio::test(start_paused = true)]
scouting
    let start = Instant::now();
    let regions = vec!["north".to_string(), "far east".to_string(), "sea".to_string()];
    let reports = scout_all(regions).await;
    reports == vec!["north: clear", "far east: clear", "sea: clear"]
    start.elapsed().as_secs() == 8
```

## Hints

- `region` is a reference into `regions`. But the task can live longer than `regions`.
- Give each task its own `String`: `for region in regions`
- `tokio::spawn(async move { scout(&region).await })`

## Solution

```diff src/lib.rs
 pub async fn scout_all(regions: Vec<String>) -> Vec<String> {
     let mut handles = Vec::new();
-    for region in &regions {
-        handles.push(tokio::spawn(async { scout(region).await }));
+    for region in regions {
+        handles.push(tokio::spawn(async move { scout(&region).await }));
```

## Quiz

What do you get from `handle.await`?

- [ ] the result of the task
- [x] a `Result`, with an `Err` if the task panicked
- [ ] an `Option`
- [ ] nothing

If a task panics, the rest of the program goes on. You see the panic as an `Err`.
