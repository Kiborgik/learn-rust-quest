---
skill: Context | `.context("...")` says what the program was doing.
crates: anyhow
---
# Where Did It Happen?

> The error says: "invalid digit found in string". But in which file? A good error tells you the place.

`context` adds a note to the error. It says what the program was doing:

```rust
use anyhow::{Context, Result};

fn read_age(text: &str) -> Result<u32> {
    text.parse().context("bad age")
}

fn load(name: &str, text: &str) -> Result<u32> {
    read_age(text).with_context(|| format!("loading {name}"))
}

let err = load("Ferris", "old").unwrap_err();
println!("{err}");
println!("{err:#}");
```

```output
loading Ferris
loading Ferris: bad age: invalid digit found in string
```

- `{err}` shows only the last note. `{err:#}` shows all notes and the cause.
- `with_context` takes a closure, so it makes the text only if there is an error.
- Both work on an `Option` too. A `None` becomes an error with your note.

## Task

1. `read_level` returns the parse error without a note. Add "bad level in save".
2. `load_hero` calls `read_level` and adds "loading Ferris".

## Checks

```checks
good_save
    read_level("name=Ferris\nlevel=12").unwrap() == 12
    load_hero("Ferris", "level=3").unwrap() == 3

missing_line
    format!("{:#}", read_level("name=Ferris").unwrap_err()) == "no level line"

bad_level_has_context
    let err = read_level("level=abc").unwrap_err();
    format!("{err}") == "bad level in save"
    format!("{err:#}") == "bad level in save: invalid digit found in string"

hero_context
    let err = load_hero("Ferris", "level=abc").unwrap_err();
    format!("{err:#}") == "loading Ferris: bad level in save: invalid digit found in string"
```

## Hints

- `.parse().context("bad level in save")?`
- `read_level(save).with_context(|| format!("loading {name}"))`

## Solution

```diff src/lib.rs
 pub fn read_level(save: &str) -> Result<u32> {
     let line = save.lines().find(|l| l.starts_with("level=")).context("no level line")?;
-    let level: u32 = line["level=".len()..].trim().parse()?;
+    let level: u32 = line["level=".len()..].trim().parse().context("bad level in save")?;
@@
 pub fn load_hero(name: &str, save: &str) -> Result<u32> {
-    todo!()
+    read_level(save).with_context(|| format!("loading {name}"))
```

## Quiz

Why `with_context(|| format!(...))` and not `context(format!(...))`?

- [ ] it builds faster
- [x] the text is only made when there is an error
- [ ] it adds the line number
- [ ] `context` can't take a `String`

Most of the time there is no error. Then the closure doesn't run, and the program doesn't make a text for nothing.
