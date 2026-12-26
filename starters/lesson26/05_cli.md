---
skill: Thin tools | The tool only reads the command, calls the client and prints.
package: guildboard
stage: 5
open: src/cli.rs
uses: board.rs
crates: anyhow clap
---
# Short Commands

> Heroes want short commands, like `finish 1`. You write a command line tool for them.

The tool reads the command with `clap`, calls the client and prints the answer. It writes to `out`, so the tests can read it.

If there is an error, the message also says what the tool was doing:

```text
Error: finishing quest 9: quest 9 not found (HTTP 404)
```

The first part comes from the tool, the second one from the domain, and the last one from the client.

## Task

In `src/cli.rs`:

1. Two commands are missing: `add <TITLE> --reward <N>`, short `-r`, and `finish <ID>`.
2. `run` does the work and prints:

| Command | Output |
|---|---|
| `list` | `#1 [x] Slay the slime (50 gold)`, with `[ ]` if it's open. Or "the board is empty" |
| `add` | `posted #1: Slay the slime (50 gold)` |
| `finish` | `done #1: Slay the slime, paid 50 gold` |
| `summary` | `open 1 (20 gold) \| done 1 (50 gold paid)` |

If `finish` fails, add the note "finishing quest 9".

## Checks

```checks
mod board;

use anyhow::Result;
use board::open_board;
use clap::Parser;
use cli::{Cli, run};

async fn cmd(url: &str, args: &[&str]) -> Result<String> {
    let cli = Cli::try_parse_from(["guildboard", "--url", url].iter().chain(args))?;
    let mut out = Vec::new();
    run(cli, &mut out).await?;
    Ok(String::from_utf8(out)?)
}

parsing
    let cli = Cli::try_parse_from(["guildboard", "summary"]).unwrap();
    cli.url == "http://127.0.0.1:3000"
    Cli::try_parse_from(["guildboard", "list", "--done", "--open"]).is_err()
    Cli::try_parse_from(["guildboard", "add", "No reward"]).is_err()
    Cli::try_parse_from(["guildboard", "finish", "seven"]).is_err()

#[tokio::test]
a_day_at_the_board
    let url = open_board().await;
    cmd(&url, &["list"]).await.unwrap() == "the board is empty\n"
    cmd(&url, &["add", "Slay the slime", "--reward", "50"]).await.unwrap() == "posted #1: Slay the slime (50 gold)\n"
    cmd(&url, &["add", "Find the cat", "-r", "20"]).await.unwrap();
    cmd(&url, &["finish", "1"]).await.unwrap() == "done #1: Slay the slime, paid 50 gold\n"
    cmd(&url, &["list"]).await.unwrap() == "#1 [x] Slay the slime (50 gold)\n#2 [ ] Find the cat (20 gold)\n"
    cmd(&url, &["list", "--open"]).await.unwrap() == "#2 [ ] Find the cat (20 gold)\n"
    cmd(&url, &["list", "--done"]).await.unwrap() == "#1 [x] Slay the slime (50 gold)\n"
    cmd(&url, &["summary"]).await.unwrap() == "open 1 (20 gold) | done 1 (50 gold paid)\n"

#[tokio::test]
helpful_errors
    let url = open_board().await;
    let err = cmd(&url, &["finish", "9"]).await.unwrap_err();
    format!("{err:#}") == "finishing quest 9: quest 9 not found (HTTP 404)"
```

## Hints

- `Add { title: String, #[arg(long, short)] reward: i64 }` and `Finish { id: i64 }`
- `let client = GuildClient::new(&cli.url); match cli.command { ... }`
- The filter: `match (done, open) { (true, _) => Some(true), (_, true) => Some(false), _ => None }`
- `client.finish(id).await.with_context(|| format!("finishing quest {id}"))?`

## Solution

```diff src/cli.rs
     },
+    Add {
+        title: String,
+        #[arg(long, short)]
+        reward: i64,
+    },
+    Finish {
+        id: i64,
+    },
@@
 pub async fn run(cli: Cli, out: &mut impl Write) -> Result<()> {
-    todo!()
+    let client = GuildClient::new(&cli.url);
+    match cli.command {
+        Command::List { done, open } => {
+            let filter = match (done, open) {
+                (true, _) => Some(true),
+                (_, true) => Some(false),
+                _ => None,
+            };
+            let quests = client.list(filter).await?;
+            if quests.is_empty() {
+                writeln!(out, "the board is empty")?;
+            }
+            for quest in quests {
+                let mark = if quest.done { 'x' } else { ' ' };
+                writeln!(out, "#{} [{mark}] {} ({} gold)", quest.id, quest.title, quest.reward)?;
+            }
+        }
+        Command::Add { title, reward } => {
+            let quest = client.add(&title, reward).await?;
+            writeln!(out, "posted #{}: {} ({} gold)", quest.id, quest.title, quest.reward)?;
+        }
+        Command::Finish { id } => {
+            let quest = client.finish(id).await.with_context(|| format!("finishing quest {id}"))?;
+            writeln!(out, "done #{}: {}, paid {} gold", quest.id, quest.title, quest.reward)?;
+        }
+        Command::Summary => {
+            let s = client.summary().await?;
+            writeln!(out, "open {} ({} gold) | done {} ({} gold paid)", s.open, s.gold_waiting, s.done, s.gold_paid)?;
+        }
+    }
+    Ok(())
```

## Quiz

`run` writes to `&mut impl Write` and not with `println!`. Why?

- [ ] `println!` is slow
- [x] a test can use a `Vec<u8>` and read the text
- [ ] `println!` doesn't work with async
- [ ] `clap` wants it

You did the same in region 17.
