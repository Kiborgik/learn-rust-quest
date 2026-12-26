---
skill: Thread pools | A pool says how many threads may work.
crates: rayon
---
# Hire Your Own Crew

> The king gives you only two helpers. So your program should use two threads, and not all of them.

Normally `rayon` uses one thread for each core. If you want fewer, make your own **thread pool**:

```rust
use rayon::prelude::*;

let crew = rayon::ThreadPoolBuilder::new().num_threads(2).build().unwrap();
let (sum, threads) = crew.install(|| {
    let sum: u64 = (1..=10_u64).into_par_iter().sum();
    (sum, rayon::current_num_threads())
});
println!("{sum} with {threads} threads");
```

Everything inside of `install` runs on these threads. `install` returns the result of the closure.

It takes time to make a pool. In a real program, make it once and keep it.

## Task

`with_crew` runs `job` on a new pool with that many threads. Return the result of the job, and the number of threads in the pool.

## Checks

```checks
crews
    let items: Vec<u64> = (1..=100).collect();
    let (total, threads) = with_crew(2, || total_weight(&items));
    total == 5050
    threads == 2
    let (_, threads) = with_crew(3, || ());
    threads == 3
```

## Hints

- `rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap()`
- `crew.install(|| (job(), rayon::current_num_threads()))`

## Solution

```diff src/lib.rs
 pub fn with_crew<T: Send>(threads: usize, job: impl FnOnce() -> T + Send) -> (T, usize) {
-    todo!()
+    let crew = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
+    crew.install(|| (job(), rayon::current_num_threads()))
```

## Quiz

Where does a `par_iter` inside of `crew.install(...)` run?

- [ ] on the threads of the whole program
- [x] on the threads of `crew`
- [ ] only on the thread that called it
- [ ] on a new pool every time

The code inside doesn't change. It uses the pool that runs it.
