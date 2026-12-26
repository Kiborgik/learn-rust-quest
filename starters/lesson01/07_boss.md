---
skill: Error by error | Fix the first error, save, and look again.
fight: errors scales
---
# The Compiler Dragon

> The ground shakes. The Compiler Dragon lands in the village. Each scale on its body is a compiler error.

```art
         /\                    /\
        /  \      __  __      /  \
   /\  /    \____/ o\/o \____/    \  /\
  /  \/   /\       \  /       /\   \/  \
 /   /   /  \___   /vv\   ___/  \   \   \
     \__/       \__\__/__/       \__/
                  /    \
                 ^^    ^^
```

The file has tests, but the functions for them are missing. Each missing function gives compiler errors. Write one function, save the file, and the dragon loses scales.

You need no `if` and no loops. Every function is one line.

## Task

Write these functions at the top of the file:

- `xp_to_next_level(level: u32) -> u32` is level × level × 100.
- `is_boss_level(level: u32) -> bool` is true for every 5th level. `12 % 5` is the rest of a division: 2.
- `fire_breath_fahrenheit(celsius: f64) -> f64` is celsius × 1.8 + 32.
- `hp_percent(hp: u32, max_hp: u32) -> u8` is the health bar in whole percent, rounded down.
- `critical_hit(base: u8, multiplier: u8) -> u8` is base × multiplier, but it stops at 255.
- `average_damage(hits: [u32; 4]) -> f64` is the average of the four hits, with the fraction.
- `dodge(pos: (i32, i32)) -> (i32, i32)` swaps the two numbers.

In the tests, `!` means "not".

## Checks

```checks
head_1_xp_curve
    xp_to_next_level(1) == 100
    xp_to_next_level(3) == 900
    xp_to_next_level(10) == 10_000

head_2_boss_levels
    is_boss_level(5)
    is_boss_level(20)
    !is_boss_level(7)
    !is_boss_level(1)

head_3_fire_breath
    fire_breath_fahrenheit(0.0) == 32.0
    fire_breath_fahrenheit(100.0) == 212.0
    fire_breath_fahrenheit(-40.0) == -40.0

head_4_health_bar
    hp_percent(50, 200) == 25
    hp_percent(1, 3) == 33
    hp_percent(200, 200) == 100
    hp_percent(0, 80) == 0

head_5_critical
    critical_hit(50, 2) == 100
    critical_hit(200, 2) == 255
    critical_hit(255, 255) == 255

head_6_average
    average_damage([1, 2, 3, 4]) == 2.5
    average_damage([10, 0, 5, 5]) == 5.0
    average_damage([0, 0, 0, 1]) == 0.25

bonus_head_dodge
    dodge((2, 7)) == (7, 2)
    dodge((-1, 0)) == (0, -1)
```

## Hints

- Start with one. A comparison is already a `bool`: `fn is_boss_level(level: u32) -> bool { level % 5 == 0 }`
- In `hp_percent`, multiply before you divide, then convert: `(hp * 100 / max_hp) as u8`
- `base.saturating_mul(multiplier)` stops at 255. For Fahrenheit write `1.8` and `32.0`, with the dot.
- The average is `(hits[0] + hits[1] + hits[2] + hits[3]) as f64 / 4.0`. The dodge is `(pos.1, pos.0)`.

## Solution

```diff
+fn xp_to_next_level(level: u32) -> u32 {
+    level * level * 100
+}
+
+fn is_boss_level(level: u32) -> bool {
+    level % 5 == 0
+}
+
+fn fire_breath_fahrenheit(celsius: f64) -> f64 {
+    celsius * 1.8 + 32.0
+}
+
+fn hp_percent(hp: u32, max_hp: u32) -> u8 {
+    (hp * 100 / max_hp) as u8
+}
+
+fn critical_hit(base: u8, multiplier: u8) -> u8 {
+    base.saturating_mul(multiplier)
+}
+
+fn average_damage(hits: [u32; 4]) -> f64 {
+    (hits[0] + hits[1] + hits[2] + hits[3]) as f64 / 4.0
+}
+
+fn dodge(pos: (i32, i32)) -> (i32, i32) {
+    (pos.1, pos.0)
+}
+
 fn main() {
```

## Quiz

What does this print?

```rust
let x: i32 = 300;
println!("{}", x as u8);
```

- [ ] `255`
- [x] `44`
- [ ] `300`
- [ ] nothing, it panics

`as` cuts off what doesn't fit, without a warning: 300 - 256 is 44. If you want an error instead, use `u8::try_from(x)`.
