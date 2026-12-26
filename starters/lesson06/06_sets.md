---
skill: Sets and order | `BTree` types are always sorted. `Hash` types have no order.
---
# Unique Relics

> A collector only buys things that he doesn't have yet. And he wants his list in alphabetical order.

A **set** stores every value only once. `insert` tells you if the value was new:

```rust
use std::collections::HashSet;

let mut seen = HashSet::new();
println!("{}", seen.insert("ring"));
println!("{}", seen.insert("ring"));
```

It prints `true`, then `false`.

The `Hash` versions have no order. The `BTree` versions are always **sorted**:

```rust
use std::collections::{BTreeMap, BTreeSet};

let mut scores = BTreeMap::new();
scores.insert("zed", 1);
scores.insert("amy", 2);
for (name, score) in &scores {
    println!("{name} {score}");
}
let mut unique = BTreeSet::new();
for n in [3, 1, 3] {
    unique.insert(n);
}
println!("{unique:?}");
```

| | Unordered, fastest | Sorted |
|---|---|---|
| Key and value | `HashMap` | `BTreeMap` |
| Only values | `HashSet` | `BTreeSet` |

## Task

1. `first_duplicate` returns the first relic that shows up a second time.
2. `report` prints a different order on every run. Make it alphabetical.
3. `unique_sorted` returns every number once, smallest first.

## Checks

```checks
duplicates
    let relics = ["ring", "amulet", "crown", "amulet", "ring"];
    first_duplicate(&relics) == Some(String::from("amulet"))
    first_duplicate(&["a", "b"]) == None

reports
    let relics = ["ring", "amulet", "ring", "crown", "amulet", "ring"];
    report(&relics) == "amulet=2, crown=1, ring=3"

uniques
    unique_sorted(&[5, 1, 5, 3, 1]) == vec![1, 3, 5]
    unique_sorted(&[]) == Vec::<u32>::new()
```

## Hints

- `insert` returns `true` for a **new** value. A duplicate is `!seen.insert(*r)`.
- In `report`, change `HashMap::new()` to `BTreeMap::new()`.
- Put the values into a `BTreeSet`, then push them into a `Vec` with a loop.

## Solution

```diff
-use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
+use std::collections::{BTreeMap, BTreeSet, HashSet};
@@
 fn first_duplicate(relics: &[&str]) -> Option<String> {
     let mut seen = HashSet::new();
     for r in relics {
-        if seen.insert(*r) {
+        if !seen.insert(*r) {
@@
 fn report(relics: &[&str]) -> String {
-    let mut counts = HashMap::new();
+    let mut counts = BTreeMap::new();
@@
 fn unique_sorted(values: &[u32]) -> Vec<u32> {
-    todo!()
+    let mut unique = BTreeSet::new();
+    for value in values {
+        unique.insert(*value);
+    }
+    let mut sorted = Vec::new();
+    for value in unique {
+        sorted.push(value);
+    }
+    sorted
```

## Quiz

A test passes on your PC and fails for a friend. It compares text built from a `HashMap` loop. Why?

- [ ] `HashMap` loses entries when it grows
- [x] the order of a `HashMap` is random, on every run
- [ ] your friend has a different processor
- [ ] a `HashMap` can only be read once

If somebody can see the order, use a `BTreeMap`, or sort first.
