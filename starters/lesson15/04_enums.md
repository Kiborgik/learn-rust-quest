---
skill: Enums in JSON | `tag` decides how an enum looks in the file.
crates: serde serde_json
---
# Enums in JSON

> The game server sends spells as JSON. Each spell has a field with its type. Your `enum` has to look the same.

JSON has no enums. So `serde` can write them in different ways, and you choose one:

| Attribute | `Fireball { power: 40 }` |
|---|---|
| none | `{"Fireball":{"power":40}}` |
| `tag = "type"` | `{"type":"Fireball","power":40}` |
| `tag = "t", content = "c"` | `{"t":"Fireball","c":{"power":40}}` |
| `untagged` | `{"power":40}` |

Most web services use the second one. The names can be changed as well:

```rust
use serde::Serialize;

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
enum Door {
    WoodenDoor { hp: u32 },
    Portal,
}

println!("{}", serde_json::to_string(&[Door::WoodenDoor { hp: 9 }, Door::Portal]).unwrap());
```

```output
[{"kind":"wooden-door","hp":9},{"kind":"portal"}]
```

## Task

The JSON of `Spell` should look like the text `WIRE` in the tests, for reading and for writing. Use only attributes.

## Checks

```checks
const WIRE: &str =
    r#"[{"type":"fireball","power":40},{"type":"ice_lance","power":10,"slow":true},{"type":"shield"}]"#;

fn spells() -> Vec<Spell> {
    vec![Spell::Fireball { power: 40 }, Spell::IceLance { power: 10, slow: true }, Spell::Shield]
}

encoding
    encode(&spells()) == WIRE

decoding
    decode(WIRE) == spells()
```

## Hints

- Compare your JSON with `WIRE`. The name of the variant should be in a field called `type`.
- `#[serde(tag = "type")]`
- `ice_lance` is snake case: `#[serde(tag = "type", rename_all = "snake_case")]`

## Solution

```diff src/lib.rs
 #[derive(Debug, Serialize, Deserialize, PartialEq)]
+#[serde(tag = "type", rename_all = "snake_case")]
```

## Quiz

An `untagged` enum has no label. How does `serde` find the variant?

- [ ] by a field called `type`
- [x] it tries one after the other, until one fits
- [ ] by the number of the variant
- [ ] it always takes the first

This works, but it is slower. And if nothing fits, the error message doesn't help much. Use a `tag` if you can.
