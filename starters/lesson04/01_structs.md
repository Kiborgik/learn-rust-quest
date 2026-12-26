---
skill: Structs | A struct groups values that belong together.
---
# Guild Registration

> The guild writes down every adventurer. The clerk doesn't accept a form with empty fields.

A `struct` groups values that belong together. Each value has a name and is called a **field**:

```rust
struct Monster {
    name: String,
    hp: u32,
    angry: bool,
}

fn spawn(name: String, hp: u32) -> Monster {
    Monster { name, hp, angry: true }
}

let slime = spawn(String::from("Slime"), 12);
println!("{} has {} HP, angry: {}", slime.name, slime.hp, slime.angry);
```

- `name` alone is short for `name: name`.
- Every field needs a value.
- With `let mut slime` you can change all fields. You can't write `mut` for only one field.

## Task

A new member is active. The program should print:

```output
Ferris the Crabsmith (level 3)
Active: true
```

## Hints

- "missing field `active`" says it: give every field a value.
- `Adventurer { name, class, level: 1, active: true }`
- `hero.level` changes, so it has to be `let mut hero`.

## Solution

```diff
 fn register(name: String, class: String) -> Adventurer {
-    Adventurer { name, class, level: 1 }
+    Adventurer { name, class, level: 1, active: true }
@@
 fn main() {
-    let hero = register(String::from("Ferris"), String::from("Crabsmith"));
+    let mut hero = register(String::from("Ferris"), String::from("Crabsmith"));
```

## Quiz

You add a new field `rank` to `Adventurer`. What happens to the code that creates one?

- [ ] `rank` is 0 there
- [ ] `rank` is null there
- [x] it doesn't compile until it sets `rank`
- [ ] it crashes when it runs

The compiler shows you every place that has to set `rank`. So you can't forget one.
