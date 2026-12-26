---
skill: bail! and ensure! | `bail!` returns an error at once, `ensure!` if a test fails.
crates: anyhow
---
# Turn Back!

> The guard of the dungeon has two rules. If you break one, you can't go in.

Two short ways to say "stop, this is an error":

```rust
use anyhow::{Result, bail, ensure};

fn open(keys: u32) -> Result<()> {
    if keys == 0 {
        bail!("you have no keys");
    }
    ensure!(keys < 10, "{keys} keys are too many");
    Ok(())
}

println!("{} / {}", open(0).unwrap_err(), open(12).unwrap_err());
```

`bail!` returns an error at once. `ensure!` returns an error if the condition is false. It is like `assert!`, but it doesn't panic.

An `anyhow::Error` still knows the original error. With `downcast_ref` you ask for one type:

```rust
use std::num::ParseIntError;

let err: anyhow::Error = "x".parse::<u32>().unwrap_err().into();
println!("{}", err.downcast_ref::<ParseIntError>().is_some());
```

## Task

1. `enter_dungeon`: below level 5 the error is "level 3 is too low". Without a key it is "you have no keys". Check the level first. If all is fine, return "Ferris enters with 2 keys".
2. `is_parse_error`: did this error start as a `ParseIntError`?

## Checks

```checks
entering
    enter_dungeon("Ferris", 9, 2).unwrap() == "Ferris enters with 2 keys"
    enter_dungeon("Tiny", 3, 2).unwrap_err().to_string() == "level 3 is too low"
    enter_dungeon("Ferris", 9, 0).unwrap_err().to_string() == "you have no keys"
    enter_dungeon("Tiny", 1, 0).unwrap_err().to_string() == "level 1 is too low"

downcasting
    let parse: anyhow::Error = "x".parse::<u32>().unwrap_err().into();
    let other = anyhow::anyhow!("something else");
    is_parse_error(&parse)
    !is_parse_error(&other)
```

## Hints

- `ensure!(level >= 5, "level {level} is too low");`
- `if keys == 0 { bail!("you have no keys"); }` and at the end `Ok(format!("{name} enters with {keys} keys"))`
- `err.downcast_ref::<ParseIntError>().is_some()`

## Solution

```diff src/lib.rs
 pub fn enter_dungeon(name: &str, level: u32, keys: u32) -> Result<String> {
-    todo!()
+    ensure!(level >= 5, "level {level} is too low");
+    if keys == 0 {
+        bail!("you have no keys");
+    }
+    Ok(format!("{name} enters with {keys} keys"))
@@
 pub fn is_parse_error(err: &anyhow::Error) -> bool {
-    todo!()
+    err.downcast_ref::<ParseIntError>().is_some()
```

## Quiz

What does `ensure!(ready, "not ready")` do when `ready` is false?

- [ ] it panics
- [x] it returns an error from the function
- [ ] it prints a warning
- [ ] in release builds, nothing

An `assert!` is for bugs and ends the program. An `ensure!` is for normal problems, and the caller can react.
