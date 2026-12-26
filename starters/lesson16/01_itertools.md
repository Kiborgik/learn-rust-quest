---
skill: itertools | `sorted`, `unique` and `join` work on every iterator.
crates: itertools
ban: let mut, for * in, while, loop
golden: with .dedup
---
# More Tools for the Belt

> The writers work with lists all day. They have some extra tools for it.

The crate `itertools` adds many methods to every iterator. You only need one `use`:

```rust
use itertools::Itertools;

let names = ["Lumi", "Corro", "Lumi"];
println!("{}", names.iter().sorted().dedup().join(", "));
println!("{}", names.iter().unique().join(" and "));
let best = [("Lumi", 7), ("Corro", 9)].iter().sorted_by(|a, b| b.1.cmp(&a.1)).next();
println!("{best:?}");
```

- `dedup` removes equal items only if they are **next to each other**. `unique` removes all repeats.
- `join` works on any iterator, no `Vec` needed.
- `a.cmp(&b)` sorts from small to big, `b.cmp(&a)` from big to small. If two items are equal, `.then(...)` decides.

## Task

Write one chain of steps for each function.

1. `roster`: sorted, no repeats, joined with ", ".
2. `first_seen`: each name once, in the order of the list.
3. `podium`: the three lowest scores, the smallest first. `itertools` has a method for this.

## Checks

```checks
rosters
    roster(&["Lumi", "Ferris", "Corro", "Ferris"]) == "Corro, Ferris, Lumi"
    roster(&[]) == ""

firsts
    first_seen(&["b", "a", "b", "c", "a"]) == vec!["b", "a", "c"]

podiums
    podium(&[9, 3, 7, 1, 8]) == vec![1, 3, 7]
    podium(&[5]) == vec![5]
```

## Hints

- `names.iter().sorted().dedup().join(", ")`
- `names.iter().unique().map(|name| name.to_string()).collect()`
- `scores.iter().copied().k_smallest(3).collect()`

## Solution

```diff src/lib.rs
 pub fn roster(names: &[&str]) -> String {
-    todo!()
+    names.iter().sorted().dedup().join(", ")
@@
 pub fn first_seen(names: &[&str]) -> Vec<String> {
-    todo!()
+    names.iter().unique().map(|name| name.to_string()).collect()
@@
 pub fn podium(scores: &[u32]) -> Vec<u32> {
-    todo!()
+    scores.iter().copied().k_smallest(3).collect()
```

## Quiz

What comes out of `[1, 1, 2, 1].iter().dedup()`?

- [ ] 1, 2
- [x] 1, 2, 1
- [ ] 2
- [ ] 1, 1, 2, 1

`dedup` only compares an item with the one before it. The last 1 comes after a 2, so it stays. Sort first, or use `unique`.
