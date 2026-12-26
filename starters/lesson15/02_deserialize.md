---
skill: Reading JSON | `Deserialize` also checks that every field is there.
crates: serde serde_json
---
# Reading Old Saves

> The old save files use other names than your code. You want to read them anyway.

Now the other way: from JSON to your type. `serde` also **checks** the text:

```rust
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Potion {
    name: String,
    #[serde(rename = "type")]
    kind: String,
}

let good = serde_json::from_str::<Potion>(r#"{"name":"Red","type":"sweet","old":1}"#);
let bad = serde_json::from_str::<Potion>(r#"{"name":"Red"}"#);
println!("{good:?}");
println!("{}", bad.unwrap_err());
```

- A missing field is an error. So is a wrong type.
- Fields you don't know, like `old`, are ignored.
- `rename` is for files that use other names. In Rust, a field can't be called `type`, because `type` is a keyword.

## Task

The old saves use the names `hp` and `type`. Read them, but don't change the names of the fields in Rust.

## Checks

```checks
const OLD_SAVE: &str = r#"{ "name": "Ferris", "hp": 40, "type": "crabsmith", "legacy": true }"#;

reads_old_saves
    parse_save(OLD_SAVE).unwrap() == Hero { name: "Ferris".into(), health: 40, kind: "crabsmith".into() }

rejects_bad_saves
    let err = parse_save(r#"{ "name": "Ferris", "hp": "lots", "type": "x" }"#).unwrap_err();
    assert!(err.to_string().contains("invalid type"), "{err}");
    let err = parse_save(r#"{ "name": "Ferris", "type": "x" }"#).unwrap_err();
    assert!(err.to_string().contains("missing field `hp`"), "{err}");
```

## Hints

- "missing field `health`": the file calls it `hp`.
- `#[serde(rename = "hp")]` above `health`, and the same idea for `kind`.

## Solution

```diff src/lib.rs
 pub struct Hero {
     pub name: String,
+    #[serde(rename = "hp")]
     pub health: u32,
+    #[serde(rename = "type")]
```

## Quiz

The JSON has a field that your struct doesn't have. What happens?

- [ ] reading fails
- [x] it is ignored
- [ ] it panics
- [ ] it goes into a hidden map

So an old program can read a newer file. If you want an error instead, add `#[serde(deny_unknown_fields)]`.
