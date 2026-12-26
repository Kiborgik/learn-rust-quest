---
skill: clap | With `clap`, a struct describes the command line.
open: src/main.rs
crates: clap
---
# Read the Command Line

> The town crier calls out the news. On the command line, you tell him what to say.

`clap` turns a struct into a command line. Every field is an argument:

```rust
use clap::Parser;

#[derive(Debug, Parser)]
struct Cli {
    file: String,
    #[arg(short, long, default_value_t = 80)]
    width: u32,
}

let cli = Cli::try_parse_from(["print", "map.txt", "-w", "40"]).unwrap();
println!("{} {}", cli.file, cli.width);
```

- `file` has no `#[arg]`, so it goes by position: `print map.txt`.
- `width` is an option: `-w 40` or `--width 40`. Without it, it's 80.

In a real program you write `Cli::parse()`. It reads what the user typed. If something is wrong, it prints an error and ends the program. In tests you use `try_parse_from`. It takes a list and returns a `Result`. The first item is the name of the program.

## Task

Make `Cli` a parser. `--times` also works as `-t`. Without it, the value is 1.

## Checks

```checks
defaults
    let cli = Cli::try_parse_from(["crier", "Ferris"]).unwrap();
    announce(&cli) == "Hear ye! Ferris has arrived!"

options
    let short = Cli::try_parse_from(["crier", "Corro", "-t", "2"]).unwrap();
    let long = Cli::try_parse_from(["crier", "--times", "2", "Corro"]).unwrap();
    announce(&short) == announce(&long)
    announce(&short).lines().count() == 2

errors
    Cli::try_parse_from(["crier"]).is_err()
    Cli::try_parse_from(["crier", "Ferris", "-t", "many"]).is_err()
```

## Hints

- "no function named `try_parse_from`": the struct needs `#[derive(Debug, Parser)]`.
- Above `times`: `#[arg(short, long, default_value_t = 1)]`

## Solution

```diff src/main.rs
-#[derive(Debug)]
+#[derive(Debug, Parser)]
 struct Cli {
     name: String,
+    #[arg(short, long, default_value_t = 1)]
```

## Quiz

What is the first item in `Cli::try_parse_from([...])`?

- [ ] the first argument
- [x] the name of the program
- [ ] the subcommand
- [ ] it doesn't matter, it is always a file

A real program also gets its own name first. `clap` ignores the name, but it has to be there.
