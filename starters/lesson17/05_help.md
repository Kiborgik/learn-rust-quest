---
skill: Help pages | The `///` comments become the `--help` page.
open: src/main.rs
crates: clap
ban: version =
---
# Read the Manual

> People want to know how your tool works. So it needs a help page and a version number.

`clap` writes the help page. You only write the texts:

```rust
use clap::Parser;

#[derive(Debug, Parser)]
#[command(version = "1.0", about = "Brews potions")]
struct Cli {
    #[arg(help = "What to brew, like health")]
    potion: String,
}

let page = Cli::try_parse_from(["brew", "--help"]).unwrap_err();
println!("{page}");
```

If you write only `version`, `clap` takes the version from `Cargo.toml`.

For `try_parse_from`, `--help` is an `Err`, because the program should print the page and stop. With `Cli::parse()` the user only sees the page.

## Task

1. The page should say "Roll dice like a hero".
2. The argument `dice` gets the help text "Dice to roll, like 2d6".
3. `--version` shows the version from `Cargo.toml`. Don't write the number yourself.

## Checks

```checks
use clap::error::ErrorKind;

help
    let page = Cli::try_parse_from(["dice", "--help"]).unwrap_err();
    page.kind() == ErrorKind::DisplayHelp
    let text = page.to_string();
    text.contains("Roll dice like a hero")
    text.contains("Dice to roll, like 2d6")

version
    let page = Cli::try_parse_from(["dice", "--version"]).unwrap_err();
    page.kind() == ErrorKind::DisplayVersion
    page.to_string().contains("2.3.0")
```

## Hints

- Above the struct: `#[command(version, about = "Roll dice like a hero")]`
- Above the field: `#[arg(help = "Dice to roll, like 2d6")]`

## Solution

```diff src/main.rs
 #[derive(Debug, Parser)]
+#[command(version, about = "Roll dice like a hero")]
 struct Cli {
+    #[arg(help = "Dice to roll, like 2d6")]
```

## Quiz

A user calls your tool with `--help`. What does `Cli::parse()` do?

- [ ] it returns an `Err`
- [x] it prints the page and ends the program, with exit code 0
- [ ] it panics
- [ ] it ignores it

`--help` is not a mistake, so the exit code is 0. After a wrong argument it is 2.
