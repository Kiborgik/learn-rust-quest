---
skill: Guards | An `if` after a pattern has to be true, too.
must: @
---
# Guarded Gates

> The gate of the Hydra looks at your shape. Then it asks a question.

An `if` after a pattern is called a **guard**. The arm only runs if the guard is true:

```rust
let hp = 12;
let state = match hp {
    0 => "dead",
    x if x < 20 => "critical",
    _ => "fine",
};
println!("{state}");
```

With `@` you test a pattern and give the value a name. With a tuple you match several values at once:

```rust
let level = 14;
let badge = match level {
    n @ 1..=9 => format!("rookie {n}"),
    n => format!("master {n}"),
};
let sight = match (false, true) {
    (true, _) => "bright day",
    (false, true) => "torch light",
    (false, false) => "darkness",
};
println!("{badge}, {sight}");
```

Structs work too: `Hero { hp: 0, .. }` fits every hero with 0 HP.

## Task

1. `classify` returns "negative", "zero", "even" or "odd". Use guards.
2. In `level_badge`, nothing gives `l` a value. Use `@`.
3. In `judge`, a roll of 20 is **always** "critical".
4. `status`: 0 HP is "fallen", else 0 mana is "drained", else level 10 and up is "elite", else "ready".

## Checks

```checks
classifying
    classify(-3) == "negative"
    classify(0) == "zero"
    classify(4) == "even"
    classify(7) == "odd"

badges
    level_badge(0) == "Unranked"
    level_badge(5) == "Rookie 5"
    level_badge(10) == "Veteran 10"
    level_badge(99) == "Master 99"

judging
    judge(20, false) == "critical"
    judge(20, true) == "critical"
    judge(16, false) == "hit"
    judge(12, true) == "lucky hit"
    judge(12, false) == "miss"
    judge(1, false) == "fumble"
    judge(1, true) == "miss"

fn hero(hp: u32, mana: u32, level: u32) -> Hero {
    Hero { name: String::from("T"), hp, mana, level }
}

statuses
    status(&hero(0, 0, 20)) == "fallen"
    status(&hero(5, 0, 20)) == "drained"
    status(&hero(5, 5, 20)) == "elite"
    status(&hero(5, 5, 2)) == "ready"
```

## Hints

- `match n { x if x < 0 => "negative", 0 => "zero", x if x % 2 == 0 => "even", _ => "odd" }`
- `l @ 1..=9 => format!("Rookie {l}")`
- In `judge`, the first arm already takes the 20. Move `(20, _)` to the top.
- `Hero { level, .. } if *level >= 10 => "elite",`

## Solution

```diff
 fn classify(n: i32) -> &'static str {
-    todo!()
+    match n {
+        x if x < 0 => "negative",
+        0 => "zero",
+        x if x % 2 == 0 => "even",
+        _ => "odd",
+    }
@@
 fn level_badge(level: u32) -> String {
     match level {
         0 => String::from("Unranked"),
-        1..=9 => format!("Rookie {l}"),
-        10..=49 => format!("Veteran {l}"),
+        l @ 1..=9 => format!("Rookie {l}"),
+        l @ 10..=49 => format!("Veteran {l}"),
@@
 fn judge(roll: u32, lucky: bool) -> &'static str {
     match (roll, lucky) {
-        (r, _) if r >= 15 => "hit",
         (20, _) => "critical",
+        (r, _) if r >= 15 => "hit",
@@
 fn status(hero: &Hero) -> &'static str {
-    todo!()
+    match hero {
+        Hero { hp: 0, .. } => "fallen",
+        Hero { mana: 0, .. } => "drained",
+        Hero { level, .. } if *level >= 10 => "elite",
+        _ => "ready",
+    }
```

## Quiz

What does this print?

```rust
let n = 15;
let s = match n {
    x @ 10..=20 if x % 2 == 0 => "even",
    10..=20 => "odd",
    _ => "other",
};
println!("{s}");
```

- [ ] `even`
- [ ] `other`
- [ ] nothing, it doesn't compile
- [x] `odd`

15 is in the range, but the guard is false. So Rust tries the next arm.
