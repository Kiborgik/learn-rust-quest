---
skill: Number types | Rust never mixes two number types. You convert with `as`.
---
# The Type Smith

> The blacksmith makes things out of types. Today he mixed up the types, and all your things are broken.

| Type | Holds | Example |
|---|---|---|
| `i32`, `i64` | whole numbers | `-42` |
| `u8`, `u32`, `u64` | whole numbers from 0 up | `255` |
| `f64` | numbers with a fraction | `1.5` |
| `bool` | yes or no | `true` |
| `char` | one character, single quotes | `'R'` |
| `&str` | text, double quotes | `"hi"` |

The number in a name is its size in bits. A `u8` holds 0 to 255, a `u16` goes up to 65535.

A **tuple** groups values of different types. An **array** holds many of one type. Both count from 0.

```rust
let position: (i32, char) = (3, 'N');
let loot: [u32; 3] = [10, 20, 30];
println!("{} {}", position.0, loot[2]);
```

Two rules for numbers:

- Rust never mixes two number types by itself. Convert one of them with `as`: `small as u64`.
- A `u8` can't hold 260, so `250_u8 + 10` doesn't compile. If this happens while the program runs, a normal build stops with an error. A release build starts again at 0, and the result is 4. To stop at 255, write `250_u8.saturating_add(10)`.

## Task

Fix the types, the two wrong `println!`s and the two sums. `rage` should stop at 255.

```output
HP: 300, speed: 1.5, alive: true, rune: R
Position: x=10 y=-3
Last item: potion
Treasury: 10000001234
Rage: 255
```

## Hints

- Start at the top, one error at a time. 300 doesn't fit into a `u8`, but it fits into a `u16` or `u32`.
- `1.5` is an `f64`. `true` has no quotes. A `char` has single quotes.
- Counting starts at 0, so the last of 3 items is `[2]`, and `y` is `position.1`.
- `pocket_gold as u64 + royal_vault` and `rage.saturating_add(10)`

## Solution

```diff
 fn main() {
-    let max_hp: u8 = 300;
-    let speed: i32 = 1.5;
-    let is_alive: bool = "true";
-    let rune: char = "R";
+    let max_hp: u16 = 300;
+    let speed: f64 = 1.5;
+    let is_alive: bool = true;
+    let rune: char = 'R';
@@ fn main
     println!("HP: {max_hp}, speed: {speed}, alive: {is_alive}, rune: {rune}");
-    println!("Position: x={} y={}", position.0, position.0);
-    println!("Last item: {}", inventory[3]);
+    println!("Position: x={} y={}", position.0, position.1);
+    println!("Last item: {}", inventory[2]);
@@ fn main
     let royal_vault: u64 = 10_000_000_000;
-    let treasury: u64 = pocket_gold + royal_vault;
+    let treasury: u64 = pocket_gold as u64 + royal_vault;
@@ fn main
     let rage: u8 = 250;
-    let berserk = rage + 10;
+    let berserk = rage.saturating_add(10);
```

## Quiz

Every `u32` fits into a `u64`. Why does Rust still refuse this?

```rust,compile_fail
let small: u32 = 7;
let big: u64 = small;
```

- [ ] it could lose data
- [x] Rust never converts numbers silently, not even when it is safe
- [ ] a `u64` can't be made from a variable
- [ ] `small` has to be `mut`

In Rust you can see every conversion in the code: `small as u64` or `u64::from(small)`.
