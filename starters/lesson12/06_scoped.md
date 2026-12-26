---
skill: Scoped threads | `thread::scope` waits for its threads, so they can borrow.
must: spawn
golden: with .chunks
---
# Scoped Swarms

> These bees always come back before the evening. So they can borrow things, and you don't have to copy anything.

`thread::scope` waits for all its threads. So these threads **can** borrow:

```rust
use std::thread;

let numbers = vec![1, 2, 3, 4];
let total = thread::scope(|s| {
    let left = s.spawn(|| numbers[..2].iter().sum::<i32>());
    let right = s.spawn(|| numbers[2..].iter().sum::<i32>());
    left.join().unwrap() + right.join().unwrap()
});
println!("{total}, and {numbers:?} is still here");
```

For a simple counter you don't need a lock. Many threads can change an **atomic** number at the same time:

```rust
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;

let hits = AtomicU32::new(0);
thread::scope(|s| {
    for word in ["a", "bb", "ccc"] {
        let hits = &hits;
        s.spawn(move || hits.fetch_add(word.len() as u32, Ordering::Relaxed));
    }
});
println!("{}", hits.load(Ordering::Relaxed));
```

`move` takes `word`. With `let hits = &hits;`, the closure takes only a reference to `hits`.

`data.chunks(100)` cuts a slice into pieces of up to 100.

## Task

1. `parallel_sum` should borrow `data` in a scope.
2. `count_big` counts the values above 50, with one thread per piece of `chunk_size`. They share one atomic counter.

## Checks

```checks
summing
    let data: Vec<u64> = (1..=100).collect();
    parallel_sum(&data) == 5050
    parallel_sum(&[]) == 0

big_ones
    let data: Vec<u32> = (1..=100).collect();
    count_big(&data, 7) == 50
    count_big(&[99, 1, 51], 1) == 2
```

## Hints

- Put everything into `thread::scope(|s| { ... })` and use `s.spawn`.
- `for chunk in data.chunks(chunk_size) { let counter = &counter; s.spawn(move || { ... }); }`
- In each thread: `for &x in chunk { if x > 50 { counter.fetch_add(1, Ordering::Relaxed); } }`

## Solution

```diff
 fn parallel_sum(data: &[u64]) -> u64 {
     let mid = data.len() / 2;
-    let left = thread::spawn(|| data[..mid].iter().sum::<u64>());
-    let right = thread::spawn(|| data[mid..].iter().sum::<u64>());
-    left.join().unwrap() + right.join().unwrap()
+    thread::scope(|s| {
+        let left = s.spawn(|| data[..mid].iter().sum::<u64>());
+        let right = s.spawn(|| data[mid..].iter().sum::<u64>());
+        left.join().unwrap() + right.join().unwrap()
+    })
@@
 fn count_big(data: &[u32], chunk_size: usize) -> u32 {
     let counter = AtomicU32::new(0);
+    thread::scope(|s| {
+        for chunk in data.chunks(chunk_size) {
+            let counter = &counter;
+            s.spawn(move || {
+                for &x in chunk {
+                    if x > 50 {
+                        counter.fetch_add(1, Ordering::Relaxed);
+                    }
+                }
+            });
+        }
+    });
```

## Quiz

Why may scoped threads borrow, and `thread::spawn` may not?

- [ ] scoped threads copy everything
- [x] the scope can't end before all of its threads do
- [ ] scoped threads run one after the other
- [ ] they use an `Arc` inside

The variables are outside of the scope. When the scope ends, all threads are done. So no thread can use a variable that is gone.
