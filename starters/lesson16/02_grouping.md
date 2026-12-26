---
skill: Counting groups | `counts` counts all items, `chunk_by` only neighbors.
crates: itertools
golden: with .max
---
# Counting and Grouping

> After the battle you count everything: the monsters, the dice rolls and the levels.

Three useful methods:

```rust
use itertools::Itertools;

let log = ["bat", "slime", "bat"];
println!("{}", log.iter().counts()[&"bat"]);

let rolls = [6, 6, 2, 6];
for (value, run) in &rolls.iter().chunk_by(|roll| **roll) {
    println!("{value} came {} times in a row", run.count());
}

let steps: Vec<i32> = [1, 4, 9].iter().array_windows().map(|[a, b]| b - a).collect();
println!("{steps:?}");
```

- `counts` counts how often each item is there. You did this with `entry` before.
- `chunk_by` makes a group of equal items that are **next to each other**. The last 6 is its own group. Don't forget the `&` in front.
- `array_windows` gives you each item together with the next one. A slice has this method, too, without `itertools`.

## Task

1. `kill_counts`: how often each monster is in the log.
2. `longest_streak`: how many equal rolls come one after the other, at most. Without rolls it is 0.
3. `biggest_jump`: the biggest step up from one level to the next. If the levels only go down, it is 0.

## Checks

```checks
counting
    let c = kill_counts(&["slime", "bat", "slime", "slime"]);
    c["slime"] == 3
    c["bat"] == 1
    c.len() == 2

streaks
    longest_streak(&[6, 6, 2, 6, 6, 6, 1]) == 3
    longest_streak(&[4]) == 1
    longest_streak(&[]) == 0

jumps
    biggest_jump(&[3, 5, 4, 9]) == 5
    biggest_jump(&[9, 8, 7]) == 0
    biggest_jump(&[1]) == 0
```

## Hints

- `log.iter().copied().counts()`
- `rolls.iter().chunk_by(|roll| **roll).into_iter().map(|(_, run)| run.count()).max().unwrap_or(0)`
- `levels.iter().array_windows().map(|[a, b]| b - a).max().unwrap_or(0).max(0)`

## Solution

```diff src/lib.rs
 pub fn kill_counts<'a>(log: &[&'a str]) -> HashMap<&'a str, usize> {
-    todo!()
+    log.iter().copied().counts()
@@
 pub fn longest_streak(rolls: &[u32]) -> usize {
-    todo!()
+    rolls.iter().chunk_by(|roll| **roll).into_iter().map(|(_, run)| run.count()).max().unwrap_or(0)
@@
 pub fn biggest_jump(levels: &[i32]) -> i32 {
-    todo!()
+    levels.iter().array_windows().map(|[a, b]| b - a).max().unwrap_or(0).max(0)
```

## Quiz

How many groups does `chunk_by` make out of `[1, 1, 2, 1]`, by value?

- [ ] 2
- [x] 3
- [ ] 4
- [ ] 1

1 and 1, then 2, then 1 again. If you want one group per value, sort first.
