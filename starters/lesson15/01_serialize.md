---
skill: Writing JSON | `Serialize` turns your type into JSON.
crates: serde serde_json
---
# Writing JSON

> The Archive stores every hero as JSON. First you learn how to write a hero.

`serde` turns your types into text and back. You derive a trait. Another crate knows the format, here `serde_json`:

```rust
use serde::Serialize;

#[derive(Serialize)]
struct Potion {
    name: String,
    heals: u32,
    tags: Vec<String>,
}

let potion = Potion { name: "Red".into(), heals: 20, tags: vec!["sweet".into()] };
println!("{}", serde_json::to_string(&potion).unwrap());
```

```output
{"name":"Red","heals":20,"tags":["sweet"]}
```

- The fields come out in the order you declared them.
- Every type inside of it needs `Serialize`, too.
- `to_string_pretty` uses many lines, so that people can read it.

The tests use **raw** text: `r#"{"a":1}"#`. Between `r#"` and `"#` you can write quotes without a `\`.

## Task

1. Make it possible to write `Hero` and `Item` as JSON.
2. `to_pretty` returns the JSON with many lines.

## Checks

```checks
fn ferris() -> Hero {
    Hero { name: "Ferris".into(), level: 3, alive: true, items: vec![Item { name: "rope".into(), weight: 2 }] }
}

compact
    to_json(&ferris()) == r#"{"name":"Ferris","level":3,"alive":true,"items":[{"name":"rope","weight":2}]}"#

pretty
    let p = to_pretty(&ferris());
    p.starts_with("{\n  \"name\": \"Ferris\",\n  \"level\": 3,")
    p.lines().count() == 11
```

## Hints

- The error says it: `Serialize` is missing for `Hero`.
- An `Item` is inside of a `Hero`, so it needs it too.
- `serde_json::to_string_pretty(hero).unwrap()`

## Solution

```diff src/lib.rs
 use serde::Serialize;

-#[derive(Debug)]
+#[derive(Debug, Serialize)]
@@
 pub struct Item {
     pub name: String,
     pub weight: u32,
 }

-#[derive(Debug)]
+#[derive(Debug, Serialize)]
@@
 pub fn to_pretty(hero: &Hero) -> String {
-    todo!()
+    serde_json::to_string_pretty(hero).unwrap()
```

## Quiz

How does `serde` know the names of your fields?

- [ ] it looks them up while the program runs
- [x] the derive writes the code for them when you build
- [ ] it reads your source file
- [ ] you list them in `Cargo.toml`

A Rust program doesn't know the names of its fields while it runs. So the derive writes the code when you build.
