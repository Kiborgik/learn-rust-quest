---
skill: TOML | The same derives also read and write TOML.
crates: serde toml
---
# Settings in TOML

> The rules of the Archive are in a TOML file, like your `Cargo.toml`. You read it with `serde`, too.

The derives are the same. Only the crate for the format is another one:

```rust
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Inn {
    name: String,
    prices: Prices,
    rooms: Vec<Room>,
}

#[derive(Debug, Deserialize)]
struct Prices {
    bed: u32,
}

#[derive(Debug, Deserialize)]
struct Room {
    beds: u32,
}

let text = r#"
name = "The Sleepy Crab"

[prices]
bed = 5

[[rooms]]
beds = 2

[[rooms]]
beds = 1
"#;
let inn: Inn = toml::from_str(text).unwrap();
println!("{} rooms, {inn:?}", inn.rooms.len());
```

- `[prices]` is a struct inside of the struct.
- Every `[[rooms]]` is one more item in a `Vec`.

## Task

`load` fails on the sample in the tests. Fix the **types**: one field is missing, and one enum has the wrong names.

## Checks

```checks
const SAMPLE: &str = r#"
title = "Rust Quest"
difficulty = "hard"

[keys]
hint = "h"
quit = "q"

[[party]]
name = "Ferris"
level = 12

[[party]]
name = "Corro"
level = 7
"#;

loads_sample
    let cfg = load(SAMPLE).unwrap();
    cfg.title == "Rust Quest"
    cfg.difficulty == Difficulty::Hard
    cfg.keys.hint == 'h'
    cfg.party.len() == 2
    cfg.party[1].name == "Corro"
    cfg.party[0].level == 12

missing_title_is_an_error
    let err = load("difficulty = \"easy\"\n[keys]\nhint=\"h\"\nquit=\"q\"\n").unwrap_err();
    assert!(err.to_string().contains("missing field `title`"), "{err}");
```

## Hints

- The tests read `cfg.party`. Add `pub party: Vec<Member>` to `Config`.
- "unknown variant `hard`": your variant is called `Hard`. So the names need a `rename_all`.
- `#[serde(rename_all = "lowercase")]` above `Difficulty`.

## Solution

```diff src/lib.rs
 #[derive(Debug, Deserialize, PartialEq)]
+#[serde(rename_all = "lowercase")]
@@
 pub struct Config {
     pub title: String,
     pub difficulty: Difficulty,
     pub keys: Keys,
+    pub party: Vec<Member>,
```

## Quiz

What does `[[party]]` start in a TOML file?

- [ ] a table inside of a table
- [x] one more item of a list
- [ ] a comment
- [ ] an `enum`

Two `[[party]]` blocks are a `Vec` with two items. With one pair of brackets it is a single struct.
