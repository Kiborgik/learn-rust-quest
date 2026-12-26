---
skill: Measuring | Measure in a release build, and look at the median.
---
# Measure First

> "My program is faster now," says the merchant. "How much faster?" asks the weigh master. "It **feels** faster." This isn't a good answer.

It is hard to guess why a program is slow. So measure it:

```rust
use std::hint::black_box;
use std::time::Instant;

let start = Instant::now();
let sum: u64 = (0..black_box(100_000_u64)).sum();
println!("{sum} in {:?}", start.elapsed());
```

`black_box` hides a value from the compiler. Without it, the compiler may calculate the result when it builds your program. Then you measure nothing.

Many people make these three mistakes:

- They measure a **debug** build. Use `cargo run --release`. It is often ten times faster.
- They measure only **once**. But another program on your PC can make one run slow. So measure many times and take the time in the middle, the **median**. One slow run doesn't change it much.
- They change ten things and then measure. Change one thing at a time.

## Task

1. `median` sorts the times and returns the one in the middle. If there are two in the middle, it returns the bigger one.
2. `verdict` compares the medians of two lists. It returns a text like "3.0x faster" or "2.0x slower". If the difference is less than 10 %, it returns "about the same".

## Checks

```checks
the_median
    median(&[930, 300, 290, 300, 310]) == 300
    median(&[7]) == 7
    median(&[4, 1, 3, 2]) == 3

faster
    verdict(&[930, 300, 290, 300, 310], &[95, 100, 480, 105, 98]) == "3.0x faster"
    verdict(&[1000], &[400]) == "2.5x faster"

slower
    verdict(&[100, 100, 100], &[900, 200, 200]) == "2.0x slower"

no_difference
    verdict(&[100, 101, 99], &[103, 98, 400]) == "about the same"
    verdict(&[1000], &[1050]) == "about the same"
    verdict(&[1000], &[960]) == "about the same"
```

## Hints

- `let mut sorted = times.to_vec(); sorted.sort(); sorted[sorted.len() / 2]`
- `let (old, new) = (median(before) as f64, median(after) as f64);`
- `if old >= new * 1.1 { format!("{:.1}x faster", old / new) } else if new >= old * 1.1 { ... } else { ... }`

## Solution

```diff
 fn median(times: &[u64]) -> u64 {
-    times[0]
+    let mut sorted = times.to_vec();
+    sorted.sort();
+    sorted[sorted.len() / 2]
@@
 fn verdict(before: &[u64], after: &[u64]) -> String {
-    todo!()
+    let (old, new) = (median(before) as f64, median(after) as f64);
+    if old >= new * 1.1 {
+        format!("{:.1}x faster", old / new)
+    } else if new >= old * 1.1 {
+        format!("{:.1}x slower", new / old)
+    } else {
+        "about the same".to_string()
+    }
```

## Quiz

Five runs took 100, 98, 480, 102 and 99 ms. How fast is your program?

- [ ] 480 ms, always assume the worst
- [ ] 176 ms, that's the average
- [x] about 100 ms, and something else on your PC made one run slow
- [ ] you can't know

One slow run changes the average a lot, but not the median. So benchmark tools show you the median.
