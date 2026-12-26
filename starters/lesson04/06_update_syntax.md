---
skill: Struct update | `..old` takes all other fields from an old value.
must: let Armor or let &Armor
---
# Copycat Armor

> The smith makes new armor from old armor and changes one or two things. But the new armor takes the name away from the old one.

With `..` you make a new value from an old one. You write only the fields that are different:

```rust
#[derive(Clone)]
struct Boots {
    name: String,
    speed: u32,
    armor: u32,
}

let plain = Boots { name: String::from("Leather"), speed: 1, armor: 2 };
let fast = Boots { speed: 5, ..plain.clone() };
let Boots { name, speed, .. } = &fast;
println!("{name}: speed {speed}, armor {}, was {}", fast.armor, plain.speed);
```

- `..plain` takes all other fields from `plain`. Numbers are copied, but a `String` **moves**. Then you can't use `plain` anymore. So the example uses `clone`.
- `..` needs a real value, not a `&Boots`.
- `let Boots { name, speed, .. } = &fast;` does the opposite: it takes a struct apart. This is called **destructuring**. Here `..` means "ignore the other fields".

## Task

1. `enchant` gets a borrowed armor. Return a copy with 5 more defense and `enchanted` set.
2. `lighten` has to return both armors.
3. `summary` returns "Iron Plate: 10", the name and the defense. Take the struct apart with `let`.

## Checks

```checks
enchanting
    let base = base_armor();
    let magic = enchant(&base);
    magic.defense == 15
    magic.enchanted
    magic.name == "Iron Plate"
    magic.weight == 20
    base == base_armor()

making_it_lighter
    let (heavy, light) = lighten();
    heavy.weight == 20
    light.weight == 5
    heavy.name == light.name

summarize
    summary(&base_armor()) == "Iron Plate: 10"
```

## Hints

- `base` is a `&Armor`: write `..base.clone()`
- `Armor { weight: 5, ..heavy.clone() }` takes nothing away from `heavy`.
- `let Armor { name, defense, .. } = armor; format!("{name}: {defense}")`

## Solution

```diff
 fn enchant(base: &Armor) -> Armor {
-    Armor { enchanted: true, defense: base.defense + 5, ..base }
+    Armor { enchanted: true, defense: base.defense + 5, ..base.clone() }
@@
 fn lighten() -> (Armor, Armor) {
     let heavy = base_armor();
-    let light = Armor { weight: 5, ..heavy };
+    let light = Armor { weight: 5, ..heavy.clone() };
@@
 fn summary(armor: &Armor) -> String {
-    todo!()
+    let Armor { name, defense, .. } = armor;
+    format!("{name}: {defense}")
```

## Quiz

Does this compile?

```rust
#[derive(Debug)]
struct S { a: String, b: u32 }

let x = S { a: String::from("hi"), b: 1 };
let y = S { a: String::from("yo"), ..x };
println!("{x:?} {y:?}");
```

- [ ] no, part of `x` has moved
- [x] yes, only the number `b` was taken from `x`
- [ ] no, `..x` has to come first
- [ ] no, `S` is not `Clone`

`y` has its own `a`. It takes only `b` from `x`, and `b` is a number, so it is copied.
