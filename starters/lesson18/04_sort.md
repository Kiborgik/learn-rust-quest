---
skill: Parallel sorting | `par_sort_by` is stable: equal items keep their order.
crates: rayon
must: par_sort_by or par_sort_by_key or par_sort_unstable_by or par_sort_unstable_by_key
---
# The Great Sorting

> Fifty thousand heroes want to know their rank. You need a fast sort.

With `rayon`, a slice can sort on all cores:

```rust
use rayon::prelude::*;

let mut v = vec![("Lumi", 3), ("Corro", 9), ("Ada", 9)];
v.par_sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
println!("{v:?}");
```

- `b.cmp(&a)` sorts from high to low. If two values are equal, `then` decides.
- `par_sort_by_key` and `par_sort` exist as well.
- `par_sort_unstable` is a bit faster, but equal items can change places.

## Task

`rank` sorts by level, the highest first. Heroes with the same level are sorted by name, from A to Z.

## Checks

```checks
fn h(name: &str, level: u32) -> Hero {
    Hero { name: name.into(), level }
}

small
    let mut v = vec![h("Lumi", 3), h("Ferris", 9), h("Corro", 9), h("Ada", 1)];
    rank(&mut v);
    let names: Vec<&str> = v.iter().map(|h| h.name.as_str()).collect();
    names == vec!["Corro", "Ferris", "Lumi", "Ada"]

large
    let mut v: Vec<Hero> = (0..50_000u32).map(|i| h(&format!("h{i:05}"), i % 100)).collect();
    rank(&mut v);
    v[0] == h("h00099", 99)
    v[1] == h("h00199", 99)
    v.last().unwrap() == &h("h49900", 0)
```

## Hints

- `heroes.par_sort_by(...)`
- `|a, b| b.level.cmp(&a.level).then(a.name.cmp(&b.name))`

## Solution

```diff src/lib.rs
 pub fn rank(heroes: &mut [Hero]) {
-    todo!()
+    heroes.par_sort_by(|a, b| b.level.cmp(&a.level).then(a.name.cmp(&b.name)));
```

## Quiz

What does a **stable** sort promise?

- [ ] it never panics
- [x] equal items stay in the order they had before
- [ ] it always takes the same time
- [ ] it needs no extra memory

For example, sort by name first, and then by level. With a stable sort, heroes with the same level are still sorted by name.
