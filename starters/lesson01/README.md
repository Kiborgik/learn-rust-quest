# 1 · The Village of Bindings

Cheat sheet for variables, types and functions.

```rust
let hero = "Ferris";
let hp: u32 = 100;
let mut gold = 10;
gold += 5;
let level = "7";
let level: u32 = level.parse().unwrap();
println!("{hero}: {hp} HP, {gold} gold, level {level}");
```

| | `mut` | `let` again (shadowing) |
|---|---|---|
| Same variable? | yes | no, a new one |
| Can the type change? | no | yes |

## Types

| Kind | Types | Example |
|---|---|---|
| Whole numbers | `i8 i16 i32 i64 i128 isize` | `-5` |
| From 0 up | `u8 u16 u32 u64 u128 usize` | `255` |
| With a fraction | `f32 f64` | `1.5` |
| Yes or no | `bool` | `true` |
| One character | `char` | `'R'` |
| Text | `&str` | `"hello"` |
| Tuple | `(i32, char)` | `(1, 'a').0` |
| Array | `[i32; 3]` | `[1, 2, 3][0]` |

## Be careful with numbers

| You write | You get |
|---|---|
| `let big: u64 = small_u32;` | an error, write `small_u32 as u64` |
| `7 / 2` | `3`, because both are whole numbers |
| `hp + 10`, but this is too big for the type | a panic in a debug build, a wrong number in a release build |
| `hp.saturating_add(10)` | stops at the maximum |
| `hp.checked_add(10)` | `None` if it doesn't fit |
| `hp.wrapping_add(10)` | starts again at 0 |
| `hp.strict_add(10)` | a panic in every build |
| `300_i32 as u8` | `44`, `as` cuts off what doesn't fit |
| `3.99_f64 as i32` | `3` |

## Useful with numbers

```rust
let (a, b) = (3_u32, 10_u32);
println!("{} {}", a.abs_diff(b), b.is_multiple_of(5));
println!("{} {}", b.div_ceil(4), a.midpoint(b));
println!("{} {} {}", b.clamp(1, 9), a.pow(2), 17_u32.isqrt());
```

```output
7 true
3 6
9 9 4
```

- `abs_diff` is the difference, and it is never negative. `is_multiple_of(5)` is the same as `% 5 == 0`.
- `div_ceil` divides and rounds up. `midpoint` is the middle.
- `clamp` keeps a number between two limits. `isqrt` is the square root without the fraction.

## Functions

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}
# fn main() { assert_eq!(add(1, 2), 3); }
```

No `;` on the last line, or the function returns `()`.

## If you know another language

| There | In Rust |
|---|---|
| `var x = 5`, `int x = 5` | `let x = 5;`, and it can't change |
| `x = 6` on any variable | only after `let mut x` |
| `return a + b;` | `a + b` as the last line |
| `printf("%d", x)`, f-strings | `println!("{x}")` |
| `int` becomes `long` by itself | write `as` or `from` |
