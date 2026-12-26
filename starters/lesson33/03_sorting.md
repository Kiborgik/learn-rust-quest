---
skill: Sorting | `sort_by_key` with a tuple sorts by the first value, then the next.
---
# Sort It Right

> "Sort the heroes," says the king. By name or by level? The best first or last? "Just sort them," says the king.

`sort` puts the smallest item first. If you want something else, you can say it:

```rust
use std::cmp::Reverse;

let mut ships = [("Argo", 50), ("Tub", 1), ("Bounty", 50)];
ships.sort_by_key(|ship| ship.1);
println!("{ships:?}");
ships.sort_by_key(|ship| Reverse(ship.1));
println!("{ships:?}");
ships.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.len().cmp(&b.0.len())));
println!("{ships:?}");
```

- `Reverse` sorts in the other direction. `b.cmp(&a)` does the same.
- `then` is used if two items are equal. A tuple as a key does the same: `(Reverse(level), name)`.
- `sort` is **stable**: equal items stay in the same order. `sort_unstable` is a bit faster, but it can change their order.

You can't use `sort` for `f64`. An `f64` can be `NaN` ("not a number"), and Rust can't say if this is bigger or smaller than a number. `f64::total_cmp` has a fixed order for all values, also for `NaN`.

## Task

1. `ranking` sorts by level, the highest first. If the level is the same, it sorts by name from A to Z.
2. `by_time` sorts the times, the fastest first. It doesn't compile yet.
3. `best_three` returns the three highest scores, the highest first. If there are fewer than three, it returns all of them.

## Checks

```checks
the_ranking
    let hero = |name, level| Hero { name, level };
    let mut heroes = [hero("Lumi", 9), hero("Zed", 30), hero("Corro", 9), hero("Ada", 30), hero("Bo", 1)];
    ranking(&mut heroes);
    heroes.map(|hero| hero.name) == ["Ada", "Zed", "Corro", "Lumi", "Bo"]

the_fastest_first
    let mut times = [12.5, 9.75, 11.0, 9.7];
    by_time(&mut times);
    times == [9.7, 9.75, 11.0, 12.5]

three_or_less
    best_three(&[4, 9, 1, 7, 9]) == [9, 9, 7]
    best_three(&[2, 5]) == [5, 2]
    best_three(&[]) == [0; 0]
```

## Hints

- `heroes.sort_by_key(|hero| (Reverse(hero.level), hero.name));`
- `times.sort_by(f64::total_cmp);`
- Make a copy with `to_vec()`, sort it with `Reverse`, and then call `truncate(3)`.

## Solution

```diff
+use std::cmp::Reverse;
+
 #[derive(Debug, Clone, PartialEq)]
@@
 fn ranking(heroes: &mut [Hero]) {
-    heroes.sort_by_key(|hero| hero.level);
+    heroes.sort_by_key(|hero| (Reverse(hero.level), hero.name));
@@
 fn by_time(times: &mut [f64]) {
-    times.sort();
+    times.sort_by(f64::total_cmp);
@@
 fn best_three(scores: &[u32]) -> Vec<u32> {
-    todo!()
+    let mut best = scores.to_vec();
+    best.sort_by_key(|score| Reverse(*score));
+    best.truncate(3);
+    best
```

## Quiz

You sort heroes by name, and then by level with `sort_by_key`. How are heroes with the **same** level ordered?

- [ ] in any order
- [x] by name, because the sort is stable
- [ ] by name, backwards
- [ ] by the time they were added

The second sort doesn't change the order of equal items. So these heroes are still sorted by name.
