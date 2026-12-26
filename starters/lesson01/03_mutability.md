---
skill: Mutable values | A value only changes if you write `mut`.
must: mut
---
# The Ever-Changing Purse

> You find a treasure chest. But your purse has a problem: the gold in it can never change.

A variable keeps its value forever, unless you write `mut`. That is short for "mutable": it can change.

```rust,compile_fail
let lives = 3;
lives = 4;
```

```rust
let mut lives = 3;
lives = 4;
lives += 1;
println!("{lives}");
```

`lives += 1` is short for `lives = lives + 1`. `-=`, `*=` and `/=` work the same way.

Why is this the default? When you read code, `mut` shows you which values can change. All other values stay the same.

## Task

Let the purse change. Leave the numbers alone.

```output
Starting gold: 10
Gold now: 30
```

## Hints

- The error says `cannot assign twice to immutable variable`. One word fixes it.
- Write `let mut gold = 10;`

## Solution

```diff
 fn main() {
-    let gold = 10;
+    let mut gold = 10;
```

## Quiz

What does this print?

```rust
let mut a = 1;
a = a + 1;
a *= 10;
println!("{a}");
```

- [ ] `11`
- [x] `20`
- [ ] `2`
- [ ] nothing, it doesn't compile

1 + 1 is 2, and 2 × 10 is 20. `a *= 10` is short for `a = a * 10`.
