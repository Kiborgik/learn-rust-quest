---
skill: Return in a macro | A `return` in a macro leaves your function.
---
# The Spell That Says No

> A function can only end itself. A macro can end the function that **you** are in.

Rust copies the code of a macro into your function. So a `return` in the macro ends **your** function:

```rust
macro_rules! some_or_zero {
    ($maybe:expr) => {
        match $maybe {
            Some(value) => value,
            None => return 0,
        }
    };
}

fn first_doubled(numbers: &[i32]) -> i32 {
    let first = some_or_zero!(numbers.first());
    first * 2
}

println!("{} {}", first_doubled(&[21]), first_doubled(&[]));
```

You know such macros: `bail!` and `ensure!` from `anyhow` work like this.

You can also pass all arguments to `format!`. Take all tokens with `$($message:tt)+`, and give them to `format!`.

## Task

Repair `ensure!`:

1. After the condition it should accept everything that `format!` accepts.
2. If the condition is false, your function should end with an `Err` and that text.

## Checks

```checks
enough_gold
    pay(&[30, 50], 100) == Ok(80)

not_enough
    pay(&[30, 50], 10) == Err("need 80 gold but have 10".to_string())

an_empty_bag
    pay(&[], 10) == Err("nothing to pay".to_string())

works_with_inline_names
    let check = |hp: i32| -> Result<i32, String> {
        ensure!(hp > 0, "{hp} is dead");
        Ok(hp)
    };
    (check(7), check(-1)) == (Ok(7), Err("-1 is dead".to_string()))
```

## Hints

- `($condition:expr, $($message:tt)+) => { ... };`
- `return Err(format!($($message)+));`

## Solution

```diff
 macro_rules! ensure {
-    ($condition:expr, $message:expr) => {
+    ($condition:expr, $($message:tt)+) => {
         if !$condition {
-            println!($message);
+            return Err(format!($($message)+));
```

## Quiz

Why can't `ensure` be a normal function?

- [ ] functions can't take a `bool`
- [x] a `return` in a function only leaves that function, not yours
- [ ] a function would be too slow
- [ ] `format!` doesn't work in functions

The code of the macro is in your function, so its `return` is yours. A normal function can't do that.
