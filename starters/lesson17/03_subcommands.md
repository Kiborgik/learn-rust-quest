---
skill: Subcommands | An enum gives your tool several commands.
open: src/main.rs
crates: clap
---
# Many Commands

> Your tool should know several commands: attack, rest and report. Each command is a variant of an `enum`.

Some tools have several commands, like `cargo build` and `cargo test`. In `clap` you write them as an `enum`:

```rust
use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    Roll { dice: String },
    LongRest,
}

for line in [vec!["game", "roll", "2d6"], vec!["game", "long-rest"]] {
    match Cli::try_parse_from(line).unwrap().command {
        Command::Roll { dice } => println!("rolling {dice}"),
        Command::LongRest => println!("zzz"),
    }
}
```

The fields of a variant are the arguments of that command. The name gets small letters and a dash: `LongRest` is `long-rest`.

## Task

1. Connect `Command` to `Cli`.
2. `run` returns "Ferris attacks Slime", "Ferris rests 8 hours" or "Ferris is ready".

## Checks

```checks
fn go(args: &[&str]) -> String {
    run(&Cli::try_parse_from(args).unwrap())
}

commands
    go(&["quest", "attack", "Slime"]) == "Ferris attacks Slime"
    go(&["quest", "rest"]) == "Ferris rests 8 hours"
    go(&["quest", "--hero", "Corro", "rest", "--hours", "2"]) == "Corro rests 2 hours"
    go(&["quest", "status"]) == "Ferris is ready"

unknown_command
    Cli::try_parse_from(["quest", "dance"]).is_err()
    Cli::try_parse_from(["quest"]).is_err()
```

## Hints

- `clap` thinks that `command` is a normal value. Write `#[command(subcommand)]` above it.
- `match &cli.command { Command::Attack { target } => format!("{} attacks {target}", cli.hero), ... }`

## Solution

```diff src/main.rs
 struct Cli {
     #[arg(long, default_value = "Ferris")]
     hero: String,
+    #[command(subcommand)]
@@
 fn run(cli: &Cli) -> String {
-    todo!()
+    match &cli.command {
+        Command::Attack { target } => format!("{} attacks {target}", cli.hero),
+        Command::Rest { hours } => format!("{} rests {hours} hours", cli.hero),
+        Command::Status => format!("{} is ready", cli.hero),
+    }
```

## Quiz

What does a user type for the variant `LongRest`?

- [ ] `LongRest`
- [ ] `longrest`
- [x] `long-rest`
- [ ] `long_rest`

On the command line, names usually look like this. So `clap` does it, too.
