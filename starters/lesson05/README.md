# 5 · The Shapeshifter Swamp

Cheat sheet for enums, `Option` and patterns.

```rust
enum Shape {
    Circle(f64),
    Rect { w: f64, h: f64 },
    Point,
}

fn area(shape: &Shape) -> f64 {
    match shape {
        Shape::Circle(r) => 3.14 * r * r,
        Shape::Rect { w, h } => w * h,
        Shape::Point => 0.0,
    }
}
# fn main() { area(&Shape::Point); area(&Shape::Circle(1.0)); area(&Shape::Rect { w: 1.0, h: 2.0 }); }
```

## Option instead of null

```rust
fn find(id: u32) -> Option<&'static str> {
    if id == 1 { Some("Ferris") } else { None }
}
# fn main() {
let name = find(2).unwrap_or("nobody");
# assert_eq!(name, "nobody"); assert_eq!(find(1), Some("Ferris")); }
```

## Patterns

| Pattern | Fits |
|---|---|
| `_` | anything |
| `x` | anything, and calls it `x` |
| `1 \| 2` | either one |
| `3..=9` | a range |
| `n @ 1..=9` | a range, and keeps the value |
| `Some(x)` | a variant with data |
| `Point { x, .. }` | a struct, ignoring the other fields |
| `(a, 0)` | a pair with 0 at the end |
| `[first, .., last]` | a list with two or more items |
| `x if x > 5` | only when the extra condition holds |

## Short forms

```rust
let drop = Some("sword");
if let Some(item) = drop && item.len() > 3 {
    println!("{item}");
}
let mut stack = vec![1, 2, 3];
while let Some(top) = stack.pop() {
    println!("{top}");
}
println!("{}", matches!(drop, Some("sword")));
```

`let Some(item) = drop else { return };` leaves early when the pattern doesn't fit.

- Rust tries the arms from top to bottom. If a general arm comes first, the special one after it is never used. The compiler warns you: "unreachable pattern".
- `match` on a `&Enum` gives you references. Use `*n` for the plain value.

## If you know another language

| There | In Rust |
|---|---|
| `null`, `nil`, `undefined` | `Option`, and you can't forget the empty case |
| a class tree with `instanceof` | one `enum` and `match` |
| `switch` | `match`, which covers every case |
| TypeScript unions, Kotlin sealed classes | nearly the same idea |
