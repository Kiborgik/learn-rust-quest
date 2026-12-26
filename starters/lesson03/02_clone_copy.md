---
skill: Copy and clone | Rust copies small values. For a `String` you call `clone`.
---
# The Mirror Forge

> The Mirror Forge can copy any item. It copies small things by itself. For big things you have to ask.

Rust **copies** small values with a fixed size: numbers, `bool`, `char`, and tuples or arrays of them. They don't move.

```rust
let hp = 100;
let backup = hp;
println!("{hp} {backup}");
```

A `String` can be very long, so Rust never copies it by itself. If you want a copy, call `clone`:

```rust
let a = String::from("Shield");
let b = a.clone();
println!("{a} {b}");
```

New here: `{:?}` prints things that `{}` can't, like tuples.

## Task

Make both owners happy:

```output
hp=100, backup=100
pos=(3, 4), saved=(3, 4)
spell=Fireball, scroll=Fireball
For the crab!
For the crab!
original=Shield +1, copy=Shield
```

## Hints

- The numbers and the tuple are fine. Only the `String`s move.
- `let scroll = spell.clone();` keeps `spell` usable.
- `shout` keeps its text. So give the first call a copy: `shout(war_cry.clone());`

## Solution

```diff
@@ fn main
     let spell = String::from("Fireball");
-    let scroll = spell;
+    let scroll = spell.clone();
@@ fn main
     let war_cry = String::from("For the crab");
-    shout(war_cry);
+    shout(war_cry.clone());
```

## Quiz

`let b = a;` moves in one of these cases. Which one?

- [ ] `a` is an `(i32, bool)`
- [ ] `a` is a `[u8; 4]`
- [ ] `a` is a `char`
- [x] `a` is a `String`

A `String` owns memory, so it moves. The other types are only a few bytes, so Rust copies them.
