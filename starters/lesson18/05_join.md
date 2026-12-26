---
skill: Fork and join | `rayon::join` runs two jobs at once. Small jobs stay whole.
crates: rayon
must: join
---
# Cut the Work in Two

> You cut a big job into two halves. Then you cut each half again, until the parts are small.

`rayon::join` runs two jobs and returns both results. If another core is free, the jobs run at the same time:

```rust
fn sum(v: &[u64]) -> u64 {
    if v.len() <= 1000 {
        return v.iter().sum();
    }
    let (left, right) = v.split_at(v.len() / 2);
    let (a, b) = rayon::join(|| sum(left), || sum(right));
    a + b
}

let v: Vec<u64> = (1..=5000).collect();
println!("{}", sum(&v));
```

The first `if` is important. It doesn't cut small parts again, because that also takes time.

`par_iter` works the same way inside.

## Task

1. `tree_max` finds the biggest value. The small case is done, write the other one.
2. `count_paths` counts the ways through a grid, from one corner to the opposite one. You can only go right or down. Use `join` if `w + h` is above 12, and normal calls if not.

## Checks

```checks
maxes
    let v: Vec<u32> = (0..200_000).map(|i| (i * 7919) % 100_003).collect();
    tree_max(&v) == *v.iter().max().unwrap()
    tree_max(&[]) == 0
    tree_max(&[4, 9, 2]) == 9

paths
    count_paths(1, 1) == 2
    count_paths(2, 2) == 6
    count_paths(8, 8) == 12_870
```

## Hints

- `let (left, right) = v.split_at(v.len() / 2); let (a, b) = rayon::join(|| tree_max(left), || tree_max(right)); a.max(b)`
- From a corner you go right or down: `count_paths(w - 1, h) + count_paths(w, h - 1)`
- The same two calls, inside of `rayon::join(|| ..., || ...)`, if `w + h > 12`.

## Solution

```diff src/lib.rs
 pub fn tree_max(v: &[u32]) -> u32 {
     if v.len() <= 1_000 {
         return v.iter().copied().max().unwrap_or(0);
     }
-    todo!()
+    let (left, right) = v.split_at(v.len() / 2);
+    let (a, b) = rayon::join(|| tree_max(left), || tree_max(right));
+    a.max(b)
@@
 pub fn count_paths(w: u32, h: u32) -> u64 {
     if w == 0 || h == 0 {
         return 1;
     }
-    todo!()
+    if w + h <= 12 {
+        return count_paths(w - 1, h) + count_paths(w, h - 1);
+    }
+    let (right, down) = rayon::join(|| count_paths(w - 1, h), || count_paths(w, h - 1));
+    right + down
```

## Quiz

Why stop splitting at some size?

- [ ] `join` panics on small slices
- [x] for a very small job, the start takes longer than the job itself
- [ ] only so that the stack doesn't overflow
- [ ] `rayon` demands it

Each new job costs some time. For a very small job, this is more than the work itself.
