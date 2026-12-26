---
skill: Named groups | `(?<name>...)` gives a part of the match a name.
crates: regex
---
# Groups with Names

> Group 1, group 2, group 7: that is hard to remember. So you give the groups names.

Groups can have names: `(?<name>...)`.

```rust
use regex::{Captures, Regex};

let sale = Regex::new(r"(?<item>\w+) for (?<gold>\d+)").unwrap();
let text = "rope for 3, map for 12";
let first = sale.captures(text).unwrap();
println!("{} {}", &first["item"], &first["gold"]);
println!("{}", sale.replace_all(text, "$item ($gold gold)"));
println!("{}", sale.replace_all(text, |c: &Captures| c["item"].to_uppercase()));
```

```output
rope 3
rope (3 gold), map (12 gold)
ROPE, MAP
```

`replace_all` takes a template or a closure. If nothing fits, it returns the same text without a copy. `.into_owned()` makes a `String` from the result.

## Task

1. `parse_hit` turns "Ferris hits Slime for 12" into a `Hit`. Other lines give `None`.
2. `fill` puts values into a template: "Hello {name}". Names that aren't in `vars` stay as they are.

The patterns `HIT` and `VAR` are ready.

## Checks

```checks
hits
    parse_hit("[round 3] Ferris hits Slime for 12!") == Some(Hit { hero: "Ferris".into(), foe: "Slime".into(), damage: 12 })
    parse_hit("Ferris waves") == None

templates
    let mut vars = HashMap::new();
    vars.insert("name", "Ferris".to_string());
    vars.insert("gold", "7".to_string());
    fill("Hello {name}, you have {gold} gold. {name}!", &vars) == "Hello Ferris, you have 7 gold. Ferris!"
    fill("Unknown {nope} stays", &vars) == "Unknown {nope} stays"
```

## Hints

- `let c = HIT.captures(line)?;` and then `Some(Hit { hero: c["hero"].into(), foe: c["foe"].into(), damage: c["dmg"].parse().ok()? })`
- `VAR.replace_all(template, |c: &Captures| ...).into_owned()`
- In the closure: `match vars.get(&c["key"]) { Some(value) => value.clone(), None => c[0].to_string() }`

## Solution

```diff src/lib.rs
 pub fn parse_hit(line: &str) -> Option<Hit> {
-    todo!()
+    let c = HIT.captures(line)?;
+    Some(Hit { hero: c["hero"].into(), foe: c["foe"].into(), damage: c["dmg"].parse().ok()? })
@@
 pub fn fill(template: &str, vars: &HashMap<&str, String>) -> String {
-    todo!()
+    let value = |c: &Captures| match vars.get(&c["key"]) {
+        Some(value) => value.clone(),
+        None => c[0].to_string(),
+    };
+    VAR.replace_all(template, value).into_owned()
```

## Quiz

`replace_all` returns a `Cow<str>`, and not a `String`. Why?

- [ ] it can be used in threads
- [x] if nothing was replaced, it returns the old text without a copy
- [ ] a `String` can't hold Unicode
- [ ] it's older than `String`

A `Cow` is borrowed or owned. If only three of a million lines change, Rust makes only three new texts.
