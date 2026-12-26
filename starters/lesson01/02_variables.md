---
skill: Variables | `let` makes a variable, and Rust finds its type.
---
# Name Your Hero

> The village elder wants to write your name into the Book of Heroes. In Rust, you make a name with `let`.

`let` makes a variable. Rust finds the type by itself, or you write it.

```rust
let name = "Ferris";
let lives = 3;
let speed: i32 = 7;
println!("{name} has {lives} lives and speed {speed}");
```

- A name can go straight into the gap: `{name}`.
- There is no `var` and no `int x`. Only `let`.
- A variable needs a value before you read it. Rust checks this for you.

## Task

Make it print:

```output
Ferris enters the dungeon with 100 HP
```

## Hints

- Every new variable starts with `let`.
- `health` has a name but no value. Write `let health = 100;`

## Solution

```diff
 fn main() {
-    hero = "Ferris";
-    let health;
+    let hero = "Ferris";
+    let health = 100;
```

## Quiz

Why doesn't this compile?

```rust,compile_fail
let gems: i32;
println!("{gems}");
```

- [x] `gems` has no value yet
- [ ] `gems` has to be `mut`
- [ ] `{gems}` only works with text
- [ ] it needs a second type

Rust never invents a value for you. First give the variable a value, then read it.
