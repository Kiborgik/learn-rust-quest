# 3 · The Bridge of Ownership

Cheat sheet for moves, borrows, `String` and slices. This is the hardest part of Rust. Give yourself a few days.

## Three rules

1. Every value has one owner.
2. `let b = a;` and calling a function **move** the value to a new owner.
3. When the owner goes away, Rust frees the value.

```rust
let a = String::from("sword");
let b = a.clone();
let c = a;
println!("{b} {c}");
```

After `let c = a;` the variable `a` can't be used. `b` is a real copy.

Small values (numbers, `bool`, `char`, and tuples or arrays of them) are copied instead of moved.

## Who can do what

| You hold | Read | Write | Give away |
|---|---|---|---|
| the owner `x` | yes | with `mut` | yes |
| `&x` | yes | no | no |
| `&mut x` | yes | yes | no |

While a `&x` is in use, nobody can write to `x`. While a `&mut x` is in use, nobody else can touch `x` at all. A borrow ends at its **last use**, not at the `}`.

## Which parameter?

| The function... | Takes |
|---|---|
| only reads text | `&str` |
| only reads a list | `&[T]` |
| changes it for the caller | `&mut T` |
| keeps it or uses it up | `T` |

## String and &str

| | `String` | `&str` |
|---|---|---|
| Owns its text | yes | no, it is a view |
| Can grow | yes | no |
| `"hi"` in the code | no | yes |

`"hi".to_string()` and `String::from("hi")` make a `String`. `&my_string` works as a `&str`.

## Slices

```rust
let text = String::from("hello world");
let word = &text[0..5];
let loot = [10, 20, 30, 40];
let middle: &[i32] = &loot[1..3];
println!("{word} {middle:?}");
```

Text is cut at **byte** positions. Cutting through a `🦀` panics. `&text[..text.floor_char_boundary(10)]` is always safe.

## If you know another language

| There, `b = a` | In Rust |
|---|---|
| Java, C#, Python, JS: two names for one object | a move, only `b` works |
| C++: a full copy | a move, a copy needs `.clone()` |

If you get an error from the borrow checker, two places often want to change the same value. Make the borrows shorter, or return a result. While you learn, a `.clone()` is fine.
