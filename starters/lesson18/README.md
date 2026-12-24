# 18 · The Observatory

Cheat sheet for `rayon`: write `par_iter`, and all cores work.

```rust
use rayon::prelude::*;

let v = vec![5, 3, 8];
let total: u64 = v.par_iter().map(|x| x * x).sum();
let labels: Vec<String> = v.par_iter().map(|x| format!("#{x}")).collect();
let (small, big) = rayon::join(|| v.iter().min(), || v.iter().max());
println!("{total} {labels:?} {small:?} {big:?}");
```

| One core | All cores |
|---|---|
| `iter()` | `par_iter()` |
| `iter_mut()` | `par_iter_mut()` |
| `into_iter()` | `into_par_iter()` |
| `chunks(n)` | `par_chunks(n)` |
| `sort_by(f)` | `par_sort_by(f)` |

## Good to know

- `collect` keeps the order. `for_each` doesn't.
- `reduce` can join the parts in any order. So use it for plus and max, but not for minus.
- To count, every thread fills its own map with `fold`. Then `reduce` joins the maps. You don't need a lock.
- It is for **calculations**. If you wait for a network or a disk, use `async`.
- For a hundred small items, a normal loop is faster. So measure it.

## Your own thread pool

```rust
use rayon::prelude::*;

let crew = rayon::ThreadPoolBuilder::new().num_threads(2).build().unwrap();
let total: u64 = crew.install(|| (1..=100_u64).into_par_iter().sum());
println!("{total}");
```

## If you know another language

It is like `parallelStream()` in Java or `AsParallel()` in .NET. The difference: if your closure isn't safe for several threads, it doesn't compile.
