# 17 · The Town Square

Cheat sheet for command line tools with `clap`.

```rust
use clap::{Parser, Subcommand, ValueEnum};

#[derive(Parser)]
#[command(version, about = "Keeps track of your things")]
struct Cli {
    #[arg(short, long)]
    verbose: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Add {
        item: String,
        #[arg(help = "How many")]
        amount: u32,
    },
    List {
        #[arg(long, value_enum, default_value_t = Sort::Name)]
        sort: Sort,
    },
}

#[derive(Clone, ValueEnum)]
enum Sort {
    Name,
    Amount,
}
# fn main() {
let cli = Cli::try_parse_from(["bag", "-v", "add", "rope", "3"]).unwrap();
assert!(cli.verbose && matches!(cli.command, Command::Add { amount: 3, .. }));
# }
```

| The field | On the command line |
|---|---|
| `String`, no `#[arg]` | required, by position |
| `bool` with `#[arg(long)]` | a switch, `--verbose` |
| `Option<T>` | may be missing |
| `Vec<T>` | can be there several times |
| `default_value_t = 1` | 1, if the user writes nothing |
| `value_parser = clap::value_parser!(u8).range(1..=9)` | only 1 to 9 |

`clap` makes `--help`, `--version` and good error messages for you. A `///` comment above a field is also a help text.

## Keep it testable

```rust
use std::io::Write;

fn run(name: &str, out: &mut impl Write) -> std::io::Result<()> {
    writeln!(out, "Hi, {name}!")
}
# fn main() {
let mut page = Vec::new();
run("Ferris", &mut page).unwrap();
assert_eq!(page, b"Hi, Ferris!\n");
# }
```

`main` reads the real arguments and files. All other functions get normal values and write to `out`.

## If you know another language

It is like `argparse` or `click` in Python, but the rules come from your types. If a field is a `u32`, the user can't write "lots".
