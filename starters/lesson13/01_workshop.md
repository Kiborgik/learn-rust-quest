---
skill: Modules | `mod tools;` loads the file `tools.rs`. Rust loads nothing by itself.
open: src/main.rs
---
# Open the Workshop

> You open your own workshop. From now on you work with real projects. They have folders and several files.

Every quest is now a Cargo **project**. `cargo new my_app` makes the same thing for you:

```text
01_workshop/
  Cargo.toml      name and version
  src/main.rs     here it starts
  src/tools.rs    a module
```

Rust doesn't load a file by itself. You have to write it down: `mod tools;` loads `src/tools.rs`. Then `tools::count()` calls a function in it.

`env!("CARGO_PKG_VERSION")` gives you the version from `Cargo.toml` as text.

## Task

1. Make `tools.rs` a part of the program.
2. The workshop is ready. Set the version to 1.0.0.

```output
Ferris's Workshop v1.0.0
Tools on the wall: 3
```

## Hints

- The file is there, but the program doesn't load it. Write `mod tools;` at the top of `main.rs`.
- The version is in `Cargo.toml`: `version = "1.0.0"`

## Solution

```diff src/main.rs
+mod tools;
+
 fn main() {
```

```diff Cargo.toml
 name = "l13_01_workshop"
-version = "0.1.0"
+version = "1.0.0"
```

## Quiz

You add `src/utils.rs`, but no `mod utils;`. What happens?

- [ ] Cargo builds it anyway
- [x] nothing, it is ignored
- [ ] you get an error about an unused file
- [ ] it becomes a second program

Rust starts at `main.rs` or `lib.rs`. It loads only the files that have a `mod` line.
