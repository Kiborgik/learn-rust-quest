---
skill: Valid choices | `clap` stops wrong values before your code runs.
open: src/main.rs
crates: clap
---
# Only Valid Choices

> Only warriors, mages and rogues can join the guild, from level 1 to 99. `clap` should check this for you.

`clap` can stop wrong values **before** your code runs.

For a fixed list of choices, use an `enum` with `ValueEnum`. For numbers, you can set a range:

```rust
use clap::{Parser, ValueEnum};

#[derive(Clone, Debug, ValueEnum)]
enum Size {
    Small,
    Large,
}

#[derive(Debug, Parser)]
struct Cli {
    #[arg(long, value_enum, default_value_t = Size::Small)]
    size: Size,
    #[arg(long, default_value_t = 1, value_parser = clap::value_parser!(u8).range(1..=10))]
    cups: u8,
}

let order = Cli::try_parse_from(["tea", "--size", "large", "--cups", "3"]).unwrap();
println!("{order:?} {}", Cli::try_parse_from(["tea", "--cups", "11"]).is_err());
```

`--help` also shows all choices.

## Task

1. `--class` accepts warrior, mage and rogue. Nothing else.
2. `--level` goes from 1 to 99.

## Checks

```checks
valid
    let cli = Cli::try_parse_from(["hero", "--class", "mage", "--level", "40"]).unwrap();
    (cli.class, cli.level) == (Class::Mage, 40)
    let cli = Cli::try_parse_from(["hero", "--class", "rogue"]).unwrap();
    cli.level == 1

invalid
    Cli::try_parse_from(["hero", "--class", "bard"]).is_err()
    Cli::try_parse_from(["hero", "--class", "mage", "--level", "0"]).is_err()
    Cli::try_parse_from(["hero", "--class", "mage", "--level", "100"]).is_err()
```

## Hints

- The long error means: `clap` doesn't know how to read a `Class`. Add `ValueEnum` to its derives.
- `#[arg(long, default_value_t = 1, value_parser = clap::value_parser!(u8).range(1..=99))]`

## Solution

```diff src/main.rs
-#[derive(Clone, Debug, PartialEq)]
+#[derive(Clone, Debug, PartialEq, ValueEnum)]
@@
 struct Cli {
-    #[arg(long)]
+    #[arg(long, value_enum)]
     class: Class,
-    #[arg(long, default_value_t = 1)]
+    #[arg(long, default_value_t = 1, value_parser = clap::value_parser!(u8).range(1..=99))]
```

## Quiz

Why check the range in the parser and not in your own code?

- [ ] it's faster
- [x] the user gets one clear error, and your code only ever sees good values
- [ ] your code can't check ranges
- [ ] a `u8` needs it

All checks are in one place, and your own code gets shorter.
