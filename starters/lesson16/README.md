# 16 · The Scriptorium

Cheat sheet for `itertools`, `regex` and `LazyLock`.

## itertools

With `use itertools::Itertools;`, every iterator has more methods:

| Step | Does |
|---|---|
| `sorted()`, `sorted_by_key(f)`, `sorted_by(f)` | sorts |
| `unique()` | each value once |
| `dedup()` | removes an item if it is equal to the one before |
| `join(", ")` | one text |
| `counts()` | how often each value is there |
| `chunk_by(f)` | groups of equal neighbors |
| `into_grouping_map()` | collects pairs by key: `.sum()`, `.max()` |
| `array_windows::<2>()` | each item with the next one |
| `array_combinations::<2>()` | every pair |
| `cartesian_product(other)` | every item with every item of the other one |
| `minmax()` | the smallest and the largest |
| `k_smallest(3)` | the three smallest |

## regex

```rust
use regex::Regex;

let dice = Regex::new(r"(?<count>\d+)d(?<sides>\d+)").unwrap();
let found = dice.captures("roll 12d20").unwrap();
println!("{} {} {}", &found[0], &found["count"], &found["sides"]);
println!("{}", dice.replace_all("2d6 and 1d4", "$count dice"));
```

| You write | It fits |
|---|---|
| `\d` `\w` `\s` | a digit, a letter or digit, a space |
| `+` `*` `?` | one or more, any number, maybe one |
| `^` `$` `\b` | start, end, edge of a word |
| `[a-z]` | one of these |
| `(?<name>...)` | a group with a name |
| `\(` | a real bracket |

This crate is always fast, also with bad input. So it has no lookaround and no backreferences.

## Make it once

```rust
use regex::Regex;
use std::sync::LazyLock;

static NUMBER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\d+").unwrap());
# fn main() { assert!(NUMBER.is_match("a1")); }
```

Making a `Regex` is slow, but using it is fast. `LazyLock` makes it when you first need it, and keeps it.
