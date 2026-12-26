---
skill: Any JSON | `Value` holds JSON when you don't know its form.
crates: serde_json
---
# Shapeless Data

> Some JSON has no fixed form, so you can't write a struct for it. You look for single values in it.

For this there is `Value`. It can hold any JSON, and you can look into it:

```rust
use serde_json::{Value, json};

let level = 7;
let save: Value = json!({ "hero": { "name": "Ferris", "level": level }, "tags": ["fast"] });
println!("{:?}", save["hero"]["name"].as_str());
println!("{:?}", save["hero"]["shoe size"].as_u64());
println!("{}", save["tags"].as_array().map_or(0, |tags| tags.len()));
```

- `json!` builds a value. You can use your variables in it.
- `[...]` never panics here. If something isn't there, you get `null`.
- `as_str`, `as_u64`, `as_array` give an `Option`.

If you know the form of the data, use a struct. It is safer and faster.

## Task

1. `leader` is the name of the first hero in `party`.
2. `total_gold` adds the `gold` of all heroes. No gold counts as 0.
3. `event` builds `{"event":"level_up","xp":50}`.

## Checks

```checks
fn save() -> Value {
    serde_json::from_str(
        r#"{ "party": [
                { "name": "Ferris", "gold": 30 },
                { "name": "Corro" },
                { "name": "Lumi", "gold": 12 }
            ] }"#,
    )
    .unwrap()
}

leading
    leader(&save()) == Some("Ferris")
    leader(&json!({ "party": [] })) == None
    leader(&json!({})) == None

gold
    total_gold(&save()) == 42
    total_gold(&json!({})) == 0

events
    event("level_up", 50).to_string() == r#"{"event":"level_up","xp":50}"#
```

## Hints

- `save["party"][0]["name"].as_str()`
- `match save["party"].as_array() { Some(party) => party.iter().map(|hero| hero["gold"].as_u64().unwrap_or(0)).sum(), None => 0 }`
- `json!({ "event": kind, "xp": xp })`

## Solution

```diff src/lib.rs
 pub fn leader(save: &Value) -> Option<&str> {
-    todo!()
+    save["party"][0]["name"].as_str()
@@
 pub fn total_gold(save: &Value) -> u64 {
-    todo!()
+    match save["party"].as_array() {
+        Some(party) => party.iter().map(|hero| hero["gold"].as_u64().unwrap_or(0)).sum(),
+        None => 0,
+    }
@@
 pub fn event(kind: &str, xp: u32) -> Value {
-    todo!()
+    json!({ "event": kind, "xp": xp })
```

## Quiz

What is `json!({"a": 1})["b"]["c"]`?

- [ ] a panic
- [x] `null`
- [ ] `None`
- [ ] an error when you build

There is no `b`, so you get `null`. And everything inside of `null` is `null`, too.
