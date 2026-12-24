# 13 · The Workshop

Cheat sheet for Cargo projects. From here on every quest is a small project in its own folder.

```text
my_app/
  Cargo.toml       name, version, dependencies
  Cargo.lock       the exact versions in use
  src/main.rs      the program
  src/lib.rs       the library, optional
  src/tools.rs     a module, loaded with "mod tools;"
  tests/play.rs    tests that use the library from outside
```

| Command | Does |
|---|---|
| `cargo new my_app` | makes a project |
| `cargo run` | builds and starts it |
| `cargo test` | runs all tests, also the ones in the docs |
| `cargo info rand` | what is this crate, and which version is the newest? |
| `cargo add rand` | adds a crate |
| `cargo update` | uses newer versions that still fit |
| `cargo tree` | shows which crate needs which |
| `cargo doc --open` | shows the docs as a website |
| `cargo fmt` | formats the code |
| `cargo clippy` | gives you tips |

## Modules

| You write | It means |
|---|---|
| `mod tools;` | load `src/tools.rs` |
| `use crate::tools::count;` | a short name for a long path |
| `super::forge` | `forge` in the module around this one |
| `pub use forge::heat;` | others can use it from here, too |

| Word | Who can see it |
|---|---|
| nothing | this module and the ones inside it |
| `pub(crate)` | the whole project |
| `pub` | everybody |

## Dependencies

```toml
[dependencies]
rand = "0.10"
serde = { version = "1", features = ["derive"] }
```

`"0.10"` means 0.10.0 and newer, but below 0.11. `"1"` means 1.0.0 and newer, but below 2.

## Warnings

Read them. Many warnings are small bugs. You can write your own rules into `Cargo.toml`:

```toml
[lints.rust]
unsafe_code = "forbid"

[lints.clippy]
unwrap_used = "warn"
```

If a warning is wrong in one place, turn it off with a reason. If the code no longer causes this warning, the compiler tells you:

```rust
#[expect(clippy::too_many_arguments, reason = "the king wants all eight")]
fn crown(a: u8, b: u8, c: u8, d: u8, e: u8, f: u8, g: u8, h: u8) -> u8 {
    a ^ b ^ c ^ d ^ e ^ f ^ g ^ h
}
# fn main() { assert_eq!(crown(1, 1, 2, 2, 3, 3, 4, 4), 0); }
```

## One program, many systems

```rust
let open = cfg_select! {
    windows => "explorer",
    target_os = "macos" => "open",
    _ => "xdg-open",
};
println!("{open}");
```

Rust only builds one of the arms.

## If you know another language

| There | In Rust |
|---|---|
| npm, pip, Maven | Cargo, and crates.io |
| `package.json` | `Cargo.toml` |
| every file is part of the program | you write `mod` for each file |
| private per class | private per module |
