---
skill: Writing anywhere | `impl Write` accepts the terminal, a file or a `Vec`.
open: src/main.rs
crates: anyhow clap
---
# Write Anywhere

> Your tool prints its result with `println!`. A test can't read that. So the tool should write to any place that you give it.

`println!` always writes to the terminal. With the trait `Write`, a function can write to other places, too:

```rust
use std::io::Write;

fn report(gold: u32, out: &mut impl Write) -> std::io::Result<()> {
    writeln!(out, "Gold: {gold}")?;
    Ok(())
}

report(7, &mut std::io::stdout()).unwrap();
let mut page = Vec::new();
report(8, &mut page).unwrap();
println!("{:?}", String::from_utf8(page).unwrap());
```

The real program passes `stdout()`. The test passes a `Vec<u8>` and reads it afterwards.

Many tools are made like this: `main` is very small, and a function `run` does the work.

## Task

`run` prints to the terminal. Make it write to `out`.

## Checks

```checks
fn output(args: &[&str]) -> String {
    let mut buf = Vec::new();
    run(Cli::try_parse_from(args).unwrap(), &mut buf).unwrap();
    String::from_utf8(buf).unwrap()
}

captured
    output(&["potions", "2"]) == "Potion 1\nPotion 2\nTotal: 2\n"
    output(&["potions", "0"]) == "Total: 0\n"
```

## Hints

- `writeln!` works like `println!`, but its first argument is the place to write to.
- `writeln!(out, "Potion {i}")?;`

## Solution

```diff src/main.rs
 fn run(cli: Cli, out: &mut impl Write) -> anyhow::Result<()> {
     for i in 1..=cli.count {
-        println!("Potion {i}");
+        writeln!(out, "Potion {i}")?;
     }
-    println!("Total: {}", cli.count);
+    writeln!(out, "Total: {}", cli.count)?;
```

## Quiz

Which type catches output in a test?

- [ ] `String`
- [x] `Vec<u8>`
- [ ] `&str`
- [ ] `Box<str>`

Output is bytes, and a `Vec<u8>` is a `Write`. `String::from_utf8` turns the bytes into text.
