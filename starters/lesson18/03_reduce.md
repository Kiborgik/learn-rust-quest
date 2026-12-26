---
skill: Reduce | Parts can join in any order, so the order must not matter.
crates: rayon
must: par_iter or into_par_iter
---
# Many Hands, One Answer

> Every telescope counts the stars in its own part of the sky. At the end you need one number.

`reduce` makes one value out of many. You give it a start value and a function that joins two parts:

```rust
use rayon::prelude::*;

let words = ["ox", "tiger", "cat"];
let longest = words.par_iter().map(|w| w.len()).reduce(|| 0, |a, b| a.max(b));
println!("{longest}");
```

You don't know which parts `rayon` joins first. So the order must not change the result. Plus, max and joining maps are fine. Minus is not.

To count things, each thread first fills **its own** map with `fold`. Then `reduce` joins the maps:

```rust
use rayon::prelude::*;
use std::collections::HashMap;

let sizes: HashMap<usize, u32> = ["ox", "tiger", "ax"]
    .par_iter()
    .fold(HashMap::new, |mut map, word| {
        *map.entry(word.len()).or_insert(0) += 1;
        map
    })
    .reduce(HashMap::new, |mut a, b| {
        for (key, count) in b {
            *a.entry(key).or_insert(0) += count;
        }
        a
    });
println!("{}", sizes[&2]);
```

You need no lock here, because every thread has its own map.

## Task

1. `max_hit`: the highest damage, or 0.
2. `census`: how many monsters of each kind.

## Checks

```checks
maxes
    max_hit(&[3, 99, 12]) == 99
    max_hit(&[]) == 0
    let many: Vec<u32> = (0..100_000).collect();
    max_hit(&many) == 99_999

counting
    let kinds = ["slime", "bat", "slime", "orc"];
    let monsters: Vec<&str> = kinds.iter().copied().cycle().take(40_000).collect();
    let c = census(&monsters);
    c["slime"] == 20_000
    c["bat"] == 10_000
    c.len() == 3
```

## Hints

- `hits.par_iter().copied().reduce(|| 0, |a, b| a.max(b))`
- `census` is the example above, with `kind.to_string()` as the key.

## Solution

```diff src/lib.rs
 pub fn max_hit(hits: &[u32]) -> u32 {
-    todo!()
+    hits.par_iter().copied().reduce(|| 0, |a, b| a.max(b))
@@
 pub fn census(monsters: &[&str]) -> HashMap<String, usize> {
-    todo!()
+    monsters
+        .par_iter()
+        .fold(HashMap::new, |mut map, kind| {
+            *map.entry(kind.to_string()).or_insert(0) += 1;
+            map
+        })
+        .reduce(HashMap::new, |mut a, b| {
+            for (kind, count) in b {
+                *a.entry(kind).or_insert(0) += count;
+            }
+            a
+        })
```

## Quiz

Which one is **not** safe in a parallel `reduce`?

- [ ] plus
- [ ] max
- [x] minus
- [ ] joining two maps with counts

(9 - 3) - 2 is 4, but 9 - (3 - 2) is 8. So the result could change from run to run.
