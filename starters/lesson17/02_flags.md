---
skill: Options and switches | `bool` is a switch, and an `Option` may be missing.
open: src/main.rs
crates: clap
---
# Flags and Banners

> You paint banners for a party. Some are loud, some have a title, and some have tags.

The **type** of a field decides how the argument works:

```rust
use clap::Parser;

#[derive(Debug, Parser)]
struct Cli {
    #[arg(short, long)]
    fast: bool,
    #[arg(long)]
    color: Option<String>,
    #[arg(short = 'i', long = "item")]
    items: Vec<String>,
}

let cli = Cli::try_parse_from(["pack", "-f", "-i", "rope", "--item", "map"]).unwrap();
println!("{} {:?} {:?}", cli.fast, cli.color, cli.items);
```

| Type | On the command line |
|---|---|
| `bool` | a switch, there or not |
| `Option<String>` | may be missing |
| `Vec<String>` | may come several times |

Without `#[arg]`, a field goes by position. This doesn't work for a `bool`, so `clap` panics.

## Task

`--loud` or `-l` is a switch. `--tag` or `-g` can come several times. Fix the attributes.

## Checks

```checks
fn run(args: &[&str]) -> String {
    banner(&Cli::try_parse_from(args).unwrap())
}

plain
    run(&["banner", "Ferris"]) == "Ferris"
    run(&["banner", "Ferris", "--title", "Sir"]) == "Sir Ferris"

flags_and_tags
    run(&["banner", "Ferris", "-l"]) == "FERRIS!"
    run(&["banner", "Ferris", "--tag", "brave", "-g", "crab"]) == "Ferris [brave, crab]"
    run(&["banner", "--loud", "Ferris", "-g", "x"]) == "FERRIS [X]!"
```

## Hints

- `#[arg(short, long)]` above `loud`.
- The option is called `--tag`, the field `tags`: `#[arg(short = 'g', long = "tag")]`

## Solution

```diff src/main.rs
 struct Cli {
     name: String,
+    #[arg(short, long)]
@@
     title: Option<String>,
+    #[arg(short = 'g', long = "tag")]
```

## Quiz

Which type makes a `--title` that people may leave out?

- [ ] `String`
- [ ] `bool`
- [x] `Option<String>`
- [ ] `Box<String>`

An `Option` can be `None`. If the type is `String`, the user has to write it.
