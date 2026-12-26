---
skill: Variants with data | Each variant can carry its own data.
---
# Shapes with Substance

> A witch sells spells. Each spell needs different data, but all of them are in one book.

Each variant can have its **own** data:

```rust
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
}

impl Message {
    fn weight(&self) -> u32 {
        match self {
            Message::Quit => 0,
            Message::Move { x, y } => (x.abs() + y.abs()) as u32,
            Message::Write(text) => text.len() as u32,
        }
    }
}

let messages = [Message::Quit, Message::Move { x: 3, y: -4 }, Message::Write(String::from("hi"))];
for message in &messages {
    println!("{}", message.weight());
}
```

You create a variant the same way as in the `enum`: with `( )` or with `{ }`. In a `match` you get the data out the same way.

## Task

1. `starter_spells` creates one spell the wrong way.
2. `mana_cost`: a fireball costs half its damage, a heal its amount plus 5, a shield 10, a teleport |x| + |y|.

## Checks

```checks
costs
    Spell::Fireball(40).mana_cost() == 20
    Spell::Heal { amount: 20 }.mana_cost() == 25
    Spell::Shield.mana_cost() == 10
    Spell::Teleport { x: 3, y: -4 }.mana_cost() == 7

starters
    let mut total = 0;
    for s in starter_spells() {
        total += s.mana_cost();
    }
    total == 55
```

## Hints

- `Heal` has a named field: `Spell::Heal { amount: 20 }`
- `match self { Spell::Fireball(damage) => damage / 2, ... }`
- `Spell::Teleport { x, y } => (x.abs() + y.abs()) as u32`

## Solution

```diff
     fn mana_cost(&self) -> u32 {
-        todo!()
+        match self {
+            Spell::Fireball(damage) => damage / 2,
+            Spell::Heal { amount } => amount + 5,
+            Spell::Shield => 10,
+            Spell::Teleport { x, y } => (x.abs() + y.abs()) as u32,
+        }
@@
 fn starter_spells() -> [Spell; 3] {
-    [Spell::Fireball(40), Spell::Heal(20), Spell::Shield]
+    [Spell::Fireball(40), Spell::Heal { amount: 20 }, Spell::Shield]
```

## Quiz

Given `enum E { A(u32), B { v: u32 } }`, which line creates a value?

- [ ] `E::A { v: 5 }`
- [ ] `E::B(5)`
- [x] `E::A(5)`
- [ ] `E::B { 5 }`

`A` has `( )` in the enum, so you create it with `( )`. `B` has a field name: `E::B { v: 5 }`.
