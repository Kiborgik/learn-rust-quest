---
skill: Adding | `+` adds two numbers of the same type.
---
# The Broken Sum

> Write one or two sentences here. Who needs help, and why?

Now the lesson. Explain what the player needs to know, short and with an example that runs:

```rust
let apples = 1 + 2;
println!("{apples}");
```

## Task

`add` returns the sum of both numbers. Fix it.

## Checks

```checks
it_adds_both_numbers
    add(2, 3) == 5
    add(0, 0) == 0
```

## Hints

- Look at the sign between `a` and `b`.
- Write `+` in its place.

## Solution

```diff
 fn add(a: i32, b: i32) -> i32 {
-    a - b
+    a + b
```

## Quiz

Why is `a + b` an `i32`?

- [ ] because the result is small
- [x] because both numbers are `i32`
- [ ] because the function is called `add`

Rust never mixes two types of numbers. Two `i32` give an `i32`.

## Code

```rust
fn add(a: i32, b: i32) -> i32 {
    a - b
}
```
