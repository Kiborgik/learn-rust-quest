---
skill: Parallel iterators | `par_iter` uses all cores with one other word.
crates: rayon
must: into_par_iter or par_iter or par_bridge
---
# One Word Faster

> You have many telescopes, but you use only one of them. Now you use all of them at the same time.

In region 12 you gave work to threads by hand. The crate `rayon` does this for you. Write `par_iter` instead of `iter`:

```rust
use rayon::prelude::*;

let nums: Vec<u64> = (1..=1000).collect();
let total: u64 = nums.par_iter().map(|n| n * 2).sum();
let even = (0..1000).into_par_iter().filter(|n| n % 2 == 0).count();
println!("{total} {even}");
```

`rayon` uses one thread for each core of your PC. If a thread has nothing to do, it takes work from another one.

It is still Rust: if two threads could change the same thing, it doesn't compile.

For a short list this is not faster, because it also takes time to split the work.

## Task

1. `sum_of_squares` can't find `par_iter`.
2. `count_primes` counts the prime numbers below `limit`, on all cores. `is_prime` is ready.

## Checks

```checks
squares
    sum_of_squares(&[1, 2, 3]) == 14
    let big: Vec<u64> = (1..=1000).collect();
    sum_of_squares(&big) == 333_833_500

primes
    count_primes(10) == 4
    count_primes(100_000) == 9592
```

## Hints

- The methods come from a trait. Bring it in: `use rayon::prelude::*;`
- `(0..limit).into_par_iter().filter(|n| is_prime(*n)).count()`

## Solution

```diff src/lib.rs
+use rayon::prelude::*;
+
 pub fn sum_of_squares(nums: &[u64]) -> u64 {
@@
 pub fn count_primes(limit: u64) -> usize {
-    todo!()
+    (0..limit).into_par_iter().filter(|n| is_prime(*n)).count()
```

## Quiz

Why can't a `par_iter` closure push into a normal `Vec` from outside?

- [ ] `rayon` doesn't know `Vec`
- [x] many threads would change it at the same time, and Rust doesn't allow that
- [ ] such a closure can't use anything from outside
- [ ] it can, it is only slow

There can be only one writer. So let the closure **return** a value, and `collect` the results.
