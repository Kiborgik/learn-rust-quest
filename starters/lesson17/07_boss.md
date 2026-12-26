---
skill: Testable tools | Keep files in `main`, and you can test everything else.
open: src/main.rs
fight: score 17 coins
crates: anyhow clap itertools serde serde_json
---
# The Tax Collector

> The tax collector visits your workshop. "I have seventeen questions about your books," he says.

```art
                 _________
                |         |
             ___|_________|___
                /  _   _  \
               |  (-) (-)  |        _
               |     >     |       | |
               |   -----   |       |_|
             ___\_________/___     | |
            /   |  \   /  |   \    | |
           /  $ |   \_/   | $  \   \ /
          |_____|_________|_____|   V
          |                     |
          |  2 + 2 = 5  ->  4   |
          |_____________________|
```

You write your first real tool. `ledger` stores a list of your things. The Collector types seventeen commands, good ones and bad ones. Each wrong answer is one HP. The log shows what he typed, what your tool answered, and the right answer.

`run` gets the arguments and the old list as JSON. It returns the new list as JSON. An empty text means an empty list. `main` is ready: it stores the list in a file.

## Task

| Command | Answer |
|---|---|
| `add rope 3 --price 2` | "added 3 rope". The price is for one piece. Without `--price` it is 0. If the item is there already, add the amount and use the new price |
| `remove rope 1` | "removed 1 rope". At 0 the item is gone |
| | errors: "no item rope", "not enough rope (have 5)" |
| `list` | one line per item: "rope x3 @2". Or "(empty)" |
| `list --sort amount` | the biggest amount first, equal amounts by name. Without `--sort`, it sorts by `name` |
| `total` | "total: 16 gold" |

Wrong commands come back as an `Err` from `clap`. They must not panic.

## Checks

```checks
const SESSION: &[(&str, &str)] = &[
    ("add rope 3 --price 2", "added 3 rope"),
    ("add torch 2 --price 5", "added 2 torch"),
    ("add apple 1", "added 1 apple"),
    ("list", "apple x1 @0\nrope x3 @2\ntorch x2 @5"),
    ("list --sort amount", "rope x3 @2\ntorch x2 @5\napple x1 @0"),
    ("total", "total: 16 gold"),
    ("add rope 2 --price 4", "added 2 rope"),
    ("total", "total: 30 gold"),
    ("remove rope 9", "not enough rope (have 5)"),
    ("remove rope 5", "removed 5 rope"),
    ("remove rope 1", "no item rope"),
    ("add rope lots", "invalid value 'lots'"),
    ("list --sort price", "invalid value 'price'"),
    ("dance", "unrecognized subcommand 'dance'"),
    ("remove apple 1", "removed 1 apple"),
    ("remove torch 2", "removed 2 torch"),
    ("list", "(empty)"),
];

fn ask(command: &str, state: &mut String) -> String {
    let args: Vec<&str> = std::iter::once("ledger").chain(command.split(' ')).collect();
    let mut out = Vec::new();
    match run(&args, state, &mut out) {
        Ok(next) => {
            *state = next;
            String::from_utf8(out).unwrap().trim().to_string()
        }
        Err(error) => error.to_string().trim_start_matches("error: ").to_string(),
    }
}

the_fight
    let mut state = String::new();
    let mut wrong = 0;
    for (command, answer) in SESSION {
        let said = ask(command, &mut state);
        if !said.starts_with(answer) {
            println!("> ledger {command}\nyour answer: {said}\nright answer: {answer}");
            wrong += 1;
        }
    }
    HP: wrong

the_books_are_json
    let mut state = String::new();
    ask("add rope 3", &mut state);
    serde_json::from_str::<serde_json::Value>(&state).unwrap().is_object()
```

## Hints

- Three types for `clap`: `Cli` with a `#[command(subcommand)]`, `enum Command { Add { item: String, amount: u32, #[arg(long, default_value_t = 0)] price: u32 }, ... }` and `enum Sort { Name, Amount }` with `ValueEnum`.
- The books: `#[derive(Default, Serialize, Deserialize)] struct Ledger { items: BTreeMap<String, Entry> }`. Start with `if state.is_empty() { Ledger::default() } else { serde_json::from_str(state)? }`.
- `let cli = Cli::try_parse_from(args)?;`, then one `match`. Write answers with `writeln!(out, "added {amount} {item}")?`, and errors with `bail!("no item {item}")`.
- By amount: `.sorted_by(|a, b| b.1.amount.cmp(&a.1.amount).then(a.0.cmp(b.0)))`. At the end: `Ok(serde_json::to_string(&ledger)?)`

## Solution

```diff src/main.rs
-use anyhow::{Context, Result};
+use anyhow::{Context, Result, bail};
+use clap::{Parser, Subcommand, ValueEnum};
+use itertools::Itertools;
+use serde::{Deserialize, Serialize};
+use std::collections::BTreeMap;
 use std::io::Write;

+#[derive(Parser)]
+struct Cli {
+    #[command(subcommand)]
+    command: Command,
+}
+
+#[derive(Subcommand)]
+enum Command {
+    Add {
+        item: String,
+        amount: u32,
+        #[arg(long, default_value_t = 0)]
+        price: u32,
+    },
+    Remove {
+        item: String,
+        amount: u32,
+    },
+    List {
+        #[arg(long, value_enum, default_value_t = Sort::Name)]
+        sort: Sort,
+    },
+    Total,
+}
+
+#[derive(Clone, ValueEnum)]
+enum Sort {
+    Name,
+    Amount,
+}
+
+#[derive(Default, Serialize, Deserialize)]
+struct Ledger {
+    items: BTreeMap<String, Entry>,
+}
+
+#[derive(Default, Serialize, Deserialize)]
+struct Entry {
+    amount: u32,
+    price: u32,
+}
+
 fn run(args: &[&str], state: &str, out: &mut impl Write) -> Result<String> {
-    todo!()
+    let cli = Cli::try_parse_from(args)?;
+    let mut ledger: Ledger = if state.is_empty() { Ledger::default() } else { serde_json::from_str(state)? };
+    match cli.command {
+        Command::Add { item, amount, price } => {
+            writeln!(out, "added {amount} {item}")?;
+            let entry = ledger.items.entry(item).or_default();
+            entry.amount += amount;
+            entry.price = price;
+        }
+        Command::Remove { item, amount } => {
+            let Some(entry) = ledger.items.get_mut(&item) else { bail!("no item {item}") };
+            if entry.amount < amount {
+                bail!("not enough {item} (have {})", entry.amount);
+            }
+            entry.amount -= amount;
+            if entry.amount == 0 {
+                ledger.items.remove(&item);
+            }
+            writeln!(out, "removed {amount} {item}")?;
+        }
+        Command::List { .. } if ledger.items.is_empty() => writeln!(out, "(empty)")?,
+        Command::List { sort } => {
+            let rows = ledger.items.iter().sorted_by(|a, b| match sort {
+                Sort::Name => a.0.cmp(b.0),
+                Sort::Amount => b.1.amount.cmp(&a.1.amount).then(a.0.cmp(b.0)),
+            });
+            for (item, entry) in rows {
+                writeln!(out, "{item} x{} @{}", entry.amount, entry.price)?;
+            }
+        }
+        Command::Total => {
+            let total: u32 = ledger.items.values().map(|entry| entry.amount * entry.price).sum();
+            writeln!(out, "total: {total} gold")?;
+        }
+    }
+    Ok(serde_json::to_string(&ledger)?)
```

## Quiz

`run` takes the books as text and returns new ones. Why doesn't it open the file itself?

- [ ] files are slow in Rust
- [x] so a test can run it without any file
- [ ] `clap` forbids it
- [ ] JSON can't be read from a file

Keep files, clocks and the network in `main`. Then you can test all other code without them.
