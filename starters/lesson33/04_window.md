---
skill: Sliding window | Move the window: add the new item and subtract the old one.
---
# The Sliding Window

> "Which 30 days in a row were my best?" asks the merchant. You add up the days 1 to 30, then 2 to 31, then 3 to 32. This takes all day.

Compare the days 1 to 30 with the days 2 to 31. 29 of these days are the **same**. So don't add all of them again. Move the window by one day:

- add the new day,
- subtract the oldest day.

```text
[ 3  -1   8 ] 4  -9   5      sum 10
  3 [-1   8   4] -9   5      sum 10 + 4 - 3 = 11
```

Each step is only one plus and one minus. So it isn't important how big the window is.

```rust
let steps = [4, 6, 9];
let mut total = 0;
for (i, step) in steps.iter().enumerate() {
    total += step;
    if i >= 2 {
        total -= steps[i - 2];
    }
    println!("{total}");
}
```

This idea helps in many places: **keep** a result if you need it again.

## Task

`best_days` returns the best sum of `days` days in a row. The result is right, but it is too slow for long lists. If there aren't enough days, return `None`. `days` is always at least 1.

## Checks

```checks
use std::time::Instant;

still_right
    best_days(&[3, -1, 8, 4, -9, 5], 3) == Some(11)
    best_days(&[3, -1, 8, 4, -9, 5], 1) == Some(8)
    best_days(&[3, -1, 8, 4, -9, 5], 6) == Some(10)
    best_days(&[-5, -2, -7], 2) == Some(-7)
    best_days(&[1, 2], 3) == None

eighty_thousand_days
    let gold: Vec<i64> = (0..80_000).map(|day| if day < 40_000 { 1 } else { 2 }).collect();
    let start = Instant::now();
    let best = best_days(&gold, 40_000);
    let took = start.elapsed().as_millis();
    println!("It took {took} ms. 400 are allowed.");
    best == Some(80_000)
    took <= 400
```

## Hints

- Start with the first window: `let mut sum: i64 = gold.get(..days)?.iter().sum();` and `let mut best = sum;`
- For every new day `i` from `days` on: `sum += gold[i] - gold[i - days];`
- `best = best.max(sum);` and at the end `Some(best)`

## Solution

```diff
 fn best_days(gold: &[i64], days: usize) -> Option<i64> {
-    gold.windows(days).map(|window| window.iter().sum()).max()
+    let mut sum: i64 = gold.get(..days)?.iter().sum();
+    let mut best = sum;
+    for i in days..gold.len() {
+        sum += gold[i] - gold[i - days];
+        best = best.max(sum);
+    }
+    Some(best)
```

## Quiz

A list with 40,000 days, a window of 20,000. How many additions does the slow way need?

- [ ] 40,000
- [ ] 800,000
- [x] 400,000,000
- [ ] 20,000

There are about 20,000 windows with 20,000 days each. The sliding window needs only 40,000 steps.
