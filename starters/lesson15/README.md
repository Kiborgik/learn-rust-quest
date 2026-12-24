# 15 · The Archive

Cheat sheet for `serde`: describe your data once, write it in any format.

```toml
[dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
toml = "1"
```

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct Hero {
    name: String,
    level: u32,
}
# fn main() -> Result<(), Box<dyn std::error::Error>> {
let hero = Hero { name: "Ferris".into(), level: 3 };
let json = serde_json::to_string(&hero)?;
let back: Hero = serde_json::from_str(&json)?;
let config: Hero = toml::from_str("name = \"Corro\"\nlevel = 7")?;
println!("{json} {back:?} {config:?}");
# Ok(()) }
```

## Attributes

| Attribute | Does |
|---|---|
| `rename = "hp"` | another name in the file |
| `alias = "health"` | also accepts this name when reading |
| `rename_all = "camelCase"` | renames every field or variant |
| `default` | if the field is missing, uses the default value |
| `skip_serializing_if = "Option::is_none"` | doesn't write empty fields |
| `skip` | never read, never written |
| `deny_unknown_fields` | an extra field is an error |

## Enums

| Attribute | `Fireball { power: 40 }` becomes |
|---|---|
| none | `{"Fireball":{"power":40}}` |
| `tag = "type"` | `{"type":"Fireball","power":40}` |
| `untagged` | `{"power":40}` |

## JSON without a type

```rust
use serde_json::{Value, json};

let save = json!({ "party": [{ "name": "Ferris" }] });
let name = save["party"][0]["name"].as_str();
let nothing: &Value = &save["a"]["b"];
println!("{name:?} {nothing}");
```

Reading a `Value` never panics. What isn't there is `null`.

## If you know another language

- It is like Jackson or Pydantic, but the code for it is made when you build your program.
- If the file doesn't fit your type, you get an error with the line and the column.
