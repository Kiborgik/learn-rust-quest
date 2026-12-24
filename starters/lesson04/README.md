# 4 · The Guild Hall

Cheat sheet for structs, methods and `derive`.

```rust
#[derive(Debug, Clone, PartialEq)]
struct Monster {
    name: String,
    hp: u32,
}

impl Monster {
    const MAX_HP: u32 = 999;

    fn new(name: &str) -> Self {
        Self { name: name.to_string(), hp: 10 }
    }

    fn is_alive(&self) -> bool {
        self.hp > 0
    }

    fn hit(&mut self, damage: u32) {
        self.hp = self.hp.saturating_sub(damage);
    }

    fn loot(self) -> String {
        self.name
    }
}
# fn main() { let mut m = Monster::new("Slime"); m.hit(3); assert!(m.is_alive() && m.hp < Monster::MAX_HP); m.loot(); }
```

| First parameter | The method | Afterwards |
|---|---|---|
| `&self` | reads | nothing changed |
| `&mut self` | changes | the value is different |
| `self` | uses it up | the value is gone |
| none | belongs to the type, call it with `Monster::new` | |

| Kind | Example | Read a field |
|---|---|---|
| Named fields | `struct Point { x: i32 }` | `p.x` |
| Tuple struct | `struct Gold(u32);` | `g.0` |
| No fields | `struct Marker;` | |

| Derive | Gives you |
|---|---|
| `Debug` | `{:?}` and `{:#?}` |
| `Clone` | `.clone()` |
| `Copy` | a copy instead of a move, if every field is `Copy` |
| `PartialEq` | `==` and `assert_eq!` |
| `Default` | `Monster::default()`, all zero or empty |

## If you know another language

- There are no classes and there is no inheritance. A `struct` holds data, an `impl` holds the methods.
- There are no constructors. `new` is just a name everybody uses.
- You write `self` in every method: `&self`, `&mut self` or `self`.
- `mut` belongs to the variable, not to single fields.
