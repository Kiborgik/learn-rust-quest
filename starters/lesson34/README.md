# 34 · The Weigh House

Cheat sheet for fast programs. First make it right, then measure, then make it fast.

## Before you start

- Use `cargo build --release`. A debug build is often ten times slower, so don't measure it.
- First look for a loop in a loop. A better algorithm helps more than any trick.
- Measure before **and** after. If it isn't faster, undo the change.

| Tool | For |
|---|---|
| `std::time::Instant` | a quick look |
| `std::hint::black_box` | the compiler can't remove the code that you measure |
| `criterion` | real benchmarks with statistics |
| `cargo flamegraph`, `samply` | show you **where** the time goes |

## What is slow, and what is better

| Slow | Better |
|---|---|
| a `Vec` that grows step by step | `Vec::with_capacity(n)` |
| `text = format!("{text}{more}")` | `text.push_str(more)`, or `write!` |
| `.to_string()` only to compare | `&str` |
| `.collect()` in the middle | one chain, and collect at the end |
| `map.insert(k.clone(), ...)` | `*map.entry(k).or_insert(0) += 1` |
| a new buffer in every round | one buffer, and `clear()` |
| reading memory in a random order | reading it in order, row by row |
| an `enum` with one big variant | a `Box` around the big part |
| `format!`, only to print it | `write!`, or `fmt::from_fn` |
| `Option<u32>`, 8 bytes | `Option<NonZero<u32>>`, 4 bytes |

```rust
use std::fmt::Write;

let mut line = String::with_capacity(16);
for n in 1..=3 {
    line.clear();
    write!(line, "barrel {n}").unwrap();
    println!("{line}");
}
```

## Settings for a release build

```toml
[profile.release]
lto = true
codegen-units = 1
trim-paths = "object"
```

With the first two, the build takes longer, but the program is often a bit faster. The last one protects you: without it, your program can contain the name of your home folder.

For one function, you can write `#[optimize(speed)]` or `#[optimize(size)]`. This only works in a release build.
