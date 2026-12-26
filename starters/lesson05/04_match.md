---
skill: Deep patterns | A pattern can look inside a value. The first arm that fits runs.
---
# Know Your Monsters

> Your guide tells you how dangerous each creature is. But he doesn't know ghosts, and he is wrong about fire elementals.

Patterns can look deep inside a value:

```rust
enum Metal {
    Gold,
    Silver,
}

enum Loot {
    Coins(Metal, u32),
    Gem { carats: u32 },
    Nothing,
}

fn value(loot: &Loot) -> u32 {
    match loot {
        Loot::Coins(Metal::Gold, n) => n * 10,
        Loot::Coins(_, n) => *n,
        Loot::Gem { carats } => carats * 50,
        Loot::Nothing => 0,
    }
}
# fn main() { value(&Loot::Coins(Metal::Silver, 2)); value(&Loot::Coins(Metal::Gold, 2)); value(&Loot::Gem { carats: 1 }); value(&Loot::Nothing); }
```

- Rust tries the arms from top to bottom. If the second arm came first, the arm for gold would never run. The compiler warns you: "unreachable pattern".
- `loot` is a reference, so `n` is one too. `*n` is the plain number.
- `format!("{:?}", metal)` prints the name of a variant, if the enum derives `Debug`.

## Task

1. A ghost has threat 0. Fire elementals are three times as dangerous as others, but their arm never runs.
2. `name`: "Slime", "Fire Elemental" (same for water and earth), the dragon's own name, and "???" for a ghost.

## Checks

```checks
fn smaug() -> Creature {
    Creature::Dragon { name: String::from("Smaug"), heads: 3 }
}

threats
    threat(&Creature::Slime { hp: 55 }) == 5
    threat(&Creature::Elemental(Element::Fire, 7)) == 21
    threat(&Creature::Elemental(Element::Water, 7)) == 7
    threat(&smaug()) == 300
    threat(&Creature::Ghost) == 0

names
    name(&Creature::Slime { hp: 1 }) == "Slime"
    name(&Creature::Elemental(Element::Fire, 1)) == "Fire Elemental"
    name(&Creature::Elemental(Element::Earth, 1)) == "Earth Elemental"
    name(&smaug()) == "Smaug"
    name(&Creature::Ghost) == "???"
```

## Hints

- Add `Creature::Ghost => 0,` and then read the **warning**.
- The arm with `_` also takes fire elementals. Move the `Element::Fire` arm above it.
- `Creature::Elemental(element, _) => format!("{element:?} Elemental")` and `Creature::Dragon { name, .. } => name.clone()`

## Solution

```diff
 fn threat(c: &Creature) -> u32 {
     match c {
         Creature::Slime { hp } => hp / 10,
-        Creature::Elemental(_, power) => *power,
         Creature::Elemental(Element::Fire, power) => power * 3,
+        Creature::Elemental(_, power) => *power,
         Creature::Dragon { heads, .. } => heads * 100,
+        Creature::Ghost => 0,
@@
 fn name(c: &Creature) -> String {
-    todo!()
+    match c {
+        Creature::Slime { .. } => String::from("Slime"),
+        Creature::Elemental(element, _) => format!("{element:?} Elemental"),
+        Creature::Dragon { name, .. } => name.clone(),
+        Creature::Ghost => String::from("???"),
+    }
```

## Quiz

What does this print?

```rust
let p = (0, 5);
let s = match p {
    (0, y) => y * 2,
    (x, 5) => x,
    _ => 99,
};
println!("{s}");
```

- [ ] `0`
- [ ] `99`
- [ ] `5`
- [x] `10`

`(0, y)` fits, with `y = 5`. The second arm would fit too, but Rust uses only the first one that fits.
