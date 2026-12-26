---
skill: Threads | `spawn` starts a thread, and `join` waits for its result.
must: spawn
---
# The First Bee

> Thousands of bees work in the Hive, all at the same time. You start with one bee, and wait until it comes back.

A **thread** runs at the same time as the rest of your program:

```rust
use std::thread;

let worker = thread::spawn(|| 2 + 2);
println!("I can do other things here.");
let result = worker.join().unwrap();
println!("{result}");
```

- `spawn` starts the thread and gives you a handle at once.
- `join` waits for the end and gives you the result. It is an `Err` if the thread panicked.
- When `main` ends, the whole program ends, also the threads that still work. So `join` every thread that you need.

If you have many threads, put the handles into a `Vec`. Then join them all.

## Task

1. `parallel_square` doesn't wait for its thread.
2. `sum_on_workers` starts one thread for each number from 1 to `count`. Each thread returns its number × 100. Return the sum.

## Checks

```checks
squares
    parallel_square(12) == 144

workers
    sum_on_workers(4) == 1000
    sum_on_workers(0) == 0
```

## Hints

- A handle is not a number yet: `handle.join().unwrap()`
- `let handles: Vec<_> = (1..=count).map(|i| thread::spawn(move || i * 100)).collect();`
- `handles.into_iter().map(|h| h.join().unwrap()).sum()`

## Solution

```diff
 fn parallel_square(n: u64) -> u64 {
     let handle = thread::spawn(move || n * n);
-    handle
+    handle.join().unwrap()
@@
 fn sum_on_workers(count: u64) -> u64 {
-    todo!()
+    let handles: Vec<_> = (1..=count).map(|i| thread::spawn(move || i * 100)).collect();
+    handles.into_iter().map(|h| h.join().unwrap()).sum()
```

## Quiz

`main` reaches its end while a thread is still working. What happens to the thread?

- [ ] `main` waits for it
- [ ] it goes on in the background
- [x] it stops, because the whole program ends
- [ ] it panics

Without a `join`, the program doesn't wait. So the last lines of a log file can be missing, for example.
