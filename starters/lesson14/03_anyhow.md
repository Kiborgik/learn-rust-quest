---
skill: anyhow | `anyhow::Result` takes every error. Programs use it.
crates: anyhow
---
# Any Error Will Do

> Your boss doesn't want to know every kind of error. He only wants a clear message.

A program often doesn't need to know which error it is. It only stops and prints what happened. `anyhow::Result` works with all errors:

```rust
use anyhow::{Result, anyhow};

fn total(text: &str) -> Result<u32> {
    let mut sum = 0;
    for word in text.split(' ') {
        sum += word.parse::<u32>()?;
    }
    if sum == 0 {
        return Err(anyhow!("nothing to add in {text:?}"));
    }
    Ok(sum)
}

println!("{:?} {}", total("1 2").ok(), total("0").unwrap_err());
```

`anyhow!("...")` makes a new error from a text.

It is like the `Box<dyn Error>` from region 7, but with more tools. A good rule: **libraries** use `thiserror`, **programs** use `anyhow`.

## Task

1. `total_gold` adds one number per line, but its error type is a `String`. Use `anyhow`.
2. `hero_level` finds a hero in lines like "Ferris:12". If the hero isn't there, the error is "no hero named Bob".

## Checks

```checks
gold
    total_gold("1\n2\n 3").unwrap() == 6
    let err: anyhow::Error = total_gold("1\nlots").unwrap_err();
    err.to_string() == "invalid digit found in string"

levels
    let roster = "Ferris:12\nCorro:7";
    hero_level(roster, "Corro").unwrap() == 7
    hero_level(roster, "Bob").unwrap_err().to_string() == "no hero named Bob"
    hero_level("Ferris:twelve", "Ferris").is_err()
```

## Hints

- `pub fn total_gold(lines: &str) -> anyhow::Result<u32>`
- `for line in roster.lines()` and then `if let Some((hero, level)) = line.split_once(':') && hero == name { return Ok(level.trim().parse()?); }`
- After the loop: `Err(anyhow!("no hero named {name}"))`

## Solution

```diff src/lib.rs
-pub fn total_gold(lines: &str) -> Result<u32, String> {
+pub fn total_gold(lines: &str) -> anyhow::Result<u32> {
@@
 pub fn hero_level(roster: &str, name: &str) -> anyhow::Result<u32> {
-    todo!()
+    for line in roster.lines() {
+        if let Some((hero, level)) = line.split_once(':')
+            && hero == name
+        {
+            return Ok(level.trim().parse()?);
+        }
+    }
+    Err(anyhow!("no hero named {name}"))
```

## Quiz

You write a library. Which error type is best for the people who use it?

- [ ] `anyhow::Error`
- [ ] `String`
- [x] your own `enum`, made with `thiserror`
- [ ] none, `panic!`

Other people want to react to the error, for example try again. With an `enum` they can use `match`. With `anyhow` this is much harder.
