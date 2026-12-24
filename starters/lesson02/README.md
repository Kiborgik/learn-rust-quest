# 2 · The Winding Caves

Cheat sheet for `if`, loops, ranges and a first `match`.

```rust
let hp = 30;
let state = if hp < 50 { "weak" } else { "strong" };

let mut n = 1;
let first_big = loop {
    n *= 2;
    if n > 100 {
        break n;
    }
};

let mut torch = 3;
while torch > 0 {
    torch -= 1;
}

for coin in [10, 20, 30] {
    println!("{coin} {state} {first_big}");
}
```

- The condition is always a `bool`. `if 1 { }` is an error.
- `if`, `match` and `loop` can return a value.
- Join conditions with `&&` (and), `||` (or), `!` (not).

| Range | Gives |
|---|---|
| `0..3` | 0, 1, 2 |
| `0..=3` | 0, 1, 2, 3 |
| `(1..=3).rev()` | 3, 2, 1 |
| `(0..10).step_by(5)` | 0, 5 |

## Leave two loops at once

```rust
'outer: for x in 0..5 {
    for y in 0..5 {
        if x + y == 6 {
            break 'outer;
        }
    }
}
```

## match

```rust
let n = 4;
let size = match n {
    0 => "none",
    1 | 2 => "a couple",
    3..=9 => "a few",
    _ => "lots",
};
println!("{size}");
```

It has to cover every possible value. Rust uses the first arm that fits.

## If you know another language

| There | In Rust |
|---|---|
| `if (x)` with a number | `if x != 0` |
| `cond ? a : b` | `if cond { a } else { b }` |
| `for (i = 0; i < n; i++)` | `for i in 0..n` |
| `i++` | `i += 1` |
| `switch` with `break` | `match`, and you need no `break` |
| `do { } while (c)` | `loop { ...; if !c { break; } }` |
