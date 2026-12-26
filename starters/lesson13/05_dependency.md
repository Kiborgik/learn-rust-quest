---
skill: Dependencies | `Cargo.toml` lists the crates, `Cargo.lock` keeps the versions.
open: src/main.rs
---
# Borrowing Tools

> You don't have to write everything yourself. On crates.io you find the code of other people, for example dice.

A library from [crates.io](https://crates.io) is called a **crate**. You list it in `Cargo.toml`:

```toml
[dependencies]
rand = "0.10"
```

`cargo add rand` writes that line for you. The first build downloads the crate, so you need the internet once.

```rust
use rand::RngExt;

let mut rng = rand::rng();
let roll = rng.random_range(1..=6);
println!("{roll}");
```

Many crates put their methods into **traits**. Without `use rand::RngExt;` you can't call `random_range`.

A test needs the **same** random numbers every time. You get them with a **seed**. The same seed gives the same numbers:

```rust
use rand::{RngExt, SeedableRng, rngs::StdRng};

let mut a = StdRng::seed_from_u64(42);
let mut b = StdRng::seed_from_u64(42);
assert_eq!(a.random_range(1..100), b.random_range(1..100));
```

## Task

1. Add `rand`, version 0.10, to `Cargo.toml`.
2. `roll` never gives a six. Fix it.

## Checks

```checks
use rand::{SeedableRng, rngs::StdRng};

every_face_shows_up
    let mut rng = StdRng::seed_from_u64(7);
    let mut seen = [false; 7];
    for _ in 0..10_000 {
        let n = roll(&mut rng, 6);
        assert!((1..=6).contains(&n), "rolled {n} on a d6");
        seen[n as usize] = true;
    }
    assert_eq!(seen[1..], [true; 6], "some faces never came up");

seeded_is_repeatable
    let a: Vec<u32> = {
        let mut rng = StdRng::seed_from_u64(1);
        (0..20).map(|_| roll(&mut rng, 20)).collect()
    };
    let b: Vec<u32> = {
        let mut rng = StdRng::seed_from_u64(1);
        (0..20).map(|_| roll(&mut rng, 20)).collect()
    };
    a == b
```

## Hints

- "unlinked crate `rand`" means that `rand` isn't in `Cargo.toml` yet. Below `[dependencies]`, write `rand = "0.10"`
- `1..sides` stops before `sides`. Write `1..=sides`.

## Solution

```diff Cargo.toml
 [dependencies]
+rand = "0.10"
```

```diff src/main.rs
 fn roll(rng: &mut impl Rng, sides: u32) -> u32 {
-    rng.random_range(1..sides)
+    rng.random_range(1..=sides)
```

## Quiz

`rand = "0.10"` in `Cargo.toml`. Which versions may Cargo take?

- [ ] exactly 0.10.0
- [x] 0.10.0 and newer, but below 0.11
- [ ] anything from 0.10 on
- [ ] always the newest one

Cargo only uses versions that should still work with your code. If the first number is 0, a new second number means a big change. `Cargo.lock` stores the version that Cargo chose.
