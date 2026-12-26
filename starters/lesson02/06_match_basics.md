---
skill: Match | `match` has to cover every possible value.
must: match
---
# The Sorting Stone

> A magic stone looks at your dice and names the result. But it forgets some numbers, and it is wrong about "rare".

`match` compares one value with many patterns. Each line is called an **arm**. Rust uses the first arm that fits.

```rust
let n = 7;
let size = match n {
    0 => "none",
    1 | 2 => "a couple",
    3..=9 => "a few",
    _ => "lots",
};
println!("{size}");
```

- `|` means "or". `3..=9` is a range. `_` means "anything else".
- You have to cover **every** possible value. For numbers that means a `_` at the end.
- You don't need a `break`. Only one arm runs.

In this file you see the type `&'static str`. For now, read it as "text".

## Task

1. `rarity`: 1 is cursed, 2 to 14 common, 15 to 19 rare, 20 legendary. Anything else is "invalid".
2. `coins_for(enemy_level)`: level 0 drops 0, levels 1 to 5 drop 10, 6 to 10 drop 25, higher ones 100. Use a `match`.

## Checks

```checks
rarities
    rarity(1) == "cursed"
    rarity(2) == "common"
    rarity(14) == "common"
    rarity(15) == "rare"
    rarity(19) == "rare"
    rarity(20) == "legendary"
    rarity(0) == "invalid"
    rarity(21) == "invalid"

coins
    coins_for(0) == 0
    coins_for(1) == 10
    coins_for(5) == 10
    coins_for(6) == 25
    coins_for(10) == 25
    coins_for(11) == 100
    coins_for(999) == 100
```

## Hints

- "non-exhaustive patterns" means some numbers have no arm. Add `_ => "invalid",` at the end.
- `15..19` leaves out 19.
- `match enemy_level { 0 => 0, 1..=5 => 10, 6..=10 => 25, _ => 100 }`

## Solution

```diff
 fn rarity(roll: u32) -> &'static str {
     match roll {
         1 => "cursed",
         2..=14 => "common",
-        15..19 => "rare",
+        15..=19 => "rare",
         20 => "legendary",
+        _ => "invalid",
@@
 fn coins_for(enemy_level: u32) -> u32 {
-    todo!()
+    match enemy_level {
+        0 => 0,
+        1..=5 => 10,
+        6..=10 => 25,
+        _ => 100,
+    }
```

## Quiz

Why does a `match` have to cover every value?

- [x] so that a forgotten case is a compile error, and not a bug
- [ ] because `_` makes the program faster
- [ ] because arms run in random order
- [ ] because every `match` needs at least four arms

In other languages, a forgotten case in a `switch` does nothing, and you don't notice it. Rust shows you the missing case when you compile.
