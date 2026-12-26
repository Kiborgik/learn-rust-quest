---
skill: Functions | The last line without a `;` is the result.
---
# Spells and Functions

> The village wizard teaches you spells. You put something in, and you get a result.

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn greet(name: &str) {
    println!("Hi, {name}!");
}
# fn main() { greet("Ferris"); println!("{}", add(1, 2)); }
```

- Every parameter needs a type. The type of the result goes after `->`.
- The last line **without** a `;` is the result. With a `;` the function returns nothing. Rust writes "nothing" as `()`.

A block works the same way. Its last line is its value:

```rust
let v = {
    let a = 2;
    a * 3
};
println!("{v}");
```

Tests at the bottom of the file check this quest. Read them: they show what each function should do. `assert_eq!(a, b)` fails when `a` and `b` are different.

## Task

1. Fix `damage`.
2. Fix `heal`.
3. Write `gold_after_battle(gold, enemies)`. Every enemy drops 15 gold. Use `u32` everywhere.

## Checks

```checks
damage_spell
    damage(30, 12) == 18
    damage(10, 10) == 0

healing_spell
    heal(40, 25) == 65

loot
    gold_after_battle(10, 3) == 55
    gold_after_battle(0, 0) == 0
    gold_after_battle(100, 1) == 115
```

## Hints

- `attack - defense;` ends with a `;`, so the result is thrown away.
- Parameters need types: `fn heal(hp: u32, potion: u32) -> u32`
- `fn gold_after_battle(gold: u32, enemies: u32) -> u32 { gold + enemies * 15 }`

## Solution

```diff
 fn damage(attack: u32, defense: u32) -> u32 {
-    attack - defense;
+    attack - defense
 }

-fn heal(hp, potion) -> u32 {
+fn heal(hp: u32, potion: u32) -> u32 {
@@ fn heal
     hp + potion
 }

+fn gold_after_battle(gold: u32, enemies: u32) -> u32 {
+    gold + enemies * 15
+}
+
```

## Quiz

What does this print?

```rust
fn triple(n: i32) -> i32 { n * 3 }

let v = {
    let a = 2;
    triple(a) + 1
};
println!("{v}");
```

- [ ] `6`
- [x] `7`
- [ ] `9`
- [ ] nothing, it doesn't compile

The value of a block is its last line. `triple(2)` is 6, plus 1 is 7.
