---
skill: Closures | A closure is a small function that can use the variables around it.
---
# Small Spells

> At the River of Iterators you learn small spells. They are functions without a name.

A **closure** is a function without a name. It can use the variables around it:

```rust
let bonus = 10;
let boost = |x| x + bonus;
println!("{}", boost(5));
```

A function can take a closure as a parameter. `impl Fn(i32) -> i32` means: a function that takes an `i32` and returns an `i32`.

```rust
fn twice(f: impl Fn(i32) -> i32, x: i32) -> i32 {
    f(f(x))
}

fn half(x: i32) -> i32 {
    x / 2
}

println!("{} {}", twice(|x| x * 3, 2), twice(half, 20));
```

You can also pass a normal function, like `half`.

## Task

1. `apply` should take any function from `u32` to `u32`.
2. `power_up` doesn't use its multiplier.
3. `apply_n` applies `f` to `x`, `n` times in a row.

## Checks

```checks
applying
    apply(|x| x + 1, 41) == 42
    apply(triple, 5) == 15

powering
    power_up(5, 4) == 20
    power_up(7, 0) == 0

repeated
    apply_n(triple, 1, 3) == 27
    apply_n(|x| x + 2, 0, 5) == 10
    apply_n(triple, 9, 0) == 9
```

## Hints

- `fn apply(f: impl Fn(u32) -> u32, x: u32) -> u32`
- `|x| x * multiplier`
- `let mut value = x; for _ in 0..n { value = f(value); } value`

## Solution

```diff
-fn apply(f, x: u32) -> u32 {
+fn apply(f: impl Fn(u32) -> u32, x: u32) -> u32 {
@@
 fn power_up(base: u32, multiplier: u32) -> u32 {
-    let boost = |x| x * 1;
+    let boost = |x| x * multiplier;
@@
 fn apply_n(f: impl Fn(u32) -> u32, x: u32, n: u32) -> u32 {
-    todo!()
+    let mut value = x;
+    for _ in 0..n {
+        value = f(value);
+    }
+    value
```

## Quiz

What does this print?

```rust
let base = 10;
let f = |x: i32| x + base;
let base = 100;
println!("{} {base}", f(1));
```

- [ ] `101 100`
- [x] `11 100`
- [ ] `11 10`
- [ ] nothing, it doesn't compile

The closure uses the first `base`. The second `let base` makes a new variable with the same name.
