---
skill: Order in parallel | `collect` puts every result at the right position.
crates: rayon
must: par_iter or into_par_iter, par_chunks, par_iter_mut or into_par_iter
---
# Order From Chaos

> A thousand scouts come back, and you don't know in which order. But your list has to be in the right order.

You never know which thread is ready first. But `collect` puts every result at the right position:

```rust
use rayon::prelude::*;

let v = [3, 1, 2];
let labels: Vec<String> = v.par_iter().map(|n| format!("#{n}")).collect();
println!("{labels:?}");

let sums: Vec<i32> = [1, 2, 3, 4, 5].par_chunks(2).map(|part| part.iter().sum()).collect();
println!("{sums:?}");

let mut hp = [10, 20];
hp.par_iter_mut().for_each(|h| *h += 1);
println!("{hp:?}");
```

The results have the same order as the input. But if you print inside of `for_each`, the lines can come in **any** order.

## Task

1. `labels`: "Ferris (lvl 3)" for each hero, in order.
2. `chunk_sums`: cut the gems into pieces of `size` gems. Return the sum of each piece.
3. `heal_all`: more HP for all, but never above 100. Change the slice itself.

## Checks

```checks
keeps_order
    let heroes: Vec<(&str, u32)> = vec![("Ferris", 3), ("Corro", 7), ("Lumi", 1)];
    labels(&heroes) == vec!["Ferris (lvl 3)", "Corro (lvl 7)", "Lumi (lvl 1)"]
    let many: Vec<(&str, u32)> = (0..10_000).map(|i| ("x", i)).collect();
    let out = labels(&many);
    out[9_999] == "x (lvl 9999)"
    out[5_000] == "x (lvl 5000)"

chunks
    chunk_sums(&[1, 2, 3, 4, 5], 2) == vec![3, 7, 5]

healing
    let mut hp = vec![10, 95, 100];
    heal_all(&mut hp, 20);
    hp == vec![30, 100, 100]
```

## Hints

- `heroes.par_iter().map(|(name, level)| format!("{name} (lvl {level})")).collect()`
- `gems.par_chunks(size).map(|part| part.iter().sum()).collect()`
- `hp.par_iter_mut().for_each(|h| *h = (*h + amount).min(100));`

## Solution

```diff src/lib.rs
 pub fn labels(heroes: &[(&str, u32)]) -> Vec<String> {
-    todo!()
+    heroes.par_iter().map(|(name, level)| format!("{name} (lvl {level})")).collect()
@@
 pub fn chunk_sums(gems: &[u32], size: usize) -> Vec<u32> {
-    todo!()
+    gems.par_chunks(size).map(|part| part.iter().sum()).collect()
@@
 pub fn heal_all(hp: &mut [u32], amount: u32) {
-    todo!()
+    hp.par_iter_mut().for_each(|h| *h = (*h + amount).min(100));
```

## Quiz

In which order are the results of `v.par_iter().map(f).collect::<Vec<_>>()`?

- [ ] random
- [x] the same as in `v`
- [ ] sorted
- [ ] the item that is ready first comes first

Every thread knows which positions it works on. So the result is always the same.
