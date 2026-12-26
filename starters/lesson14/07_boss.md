---
skill: Good error messages | A good message names the file, the place and the reason.
open: src/config.rs
crates: anyhow thiserror
fight: lines whispers
---
# The Config Wraith

> It is midnight, and the server is down. The log only says: "something went wrong".

```art
               .-```-.
             .'       '.
            /  o     o  \
           |      ^      |
           |   \_____/   |
           |             |
            \  something /
             |  went   |
             /  wrong  \
            ( .-.  .-.  )
             '   ''   '
```

This program reads eight config files. Six of them are broken. For all six it prints the same message, and this message doesn't help.

Write a clear message for every mistake. Each unclear line is one HP.

A config needs a `name` and a `level`. The `gold` is optional. Empty lines and lines with `#` don't count.

## Task

Work in `src/config.rs`. Write a `ConfigError` with `thiserror` for `parse_config`. Let `load` use `anyhow` and say which file it was.

```output
hero.cfg: Ferris, level 12, 300 gold
slime.cfg: Slimy, level 1, 0 gold
loading oops.cfg: line 2: expected key = value
loading typo.cfg: unknown key: levle
loading nobody.cfg: missing key: name
loading ghost.cfg: missing key: level
loading words.cfg: bad number for level: invalid digit found in string
loading giant.cfg: level 120 is out of range, 1 to 99
```

The last part of the `words.cfg` line is the cause. `main` prints with `{:#}`, so you see it if your error has a `source`.

## Hints

- Start with one variant: `#[error("unknown key: {0}")] UnknownKey(String)`. Return it from `parse_config`, and look at the HP bar.
- `#[error("bad number for {key}")] BadNumber { key: String, source: ParseIntError }`, made with `.map_err(|source| ConfigError::BadNumber { key: "level".into(), source })?`
- Line numbers: `for (i, line) in text.lines().enumerate()`, and then `i + 1`.
- `load` returns `anyhow::Result<Config>`. Put `parse_config` and the range check into a helper, and wrap its result once: `check(text).with_context(|| format!("loading {file}"))`

## Solution

```diff src/config.rs
+use anyhow::{Context, ensure};
+use std::num::ParseIntError;
+use thiserror::Error;
+
 pub struct Config {
@@
-const PROBLEM: &str = "something went wrong";
+#[derive(Debug, Error)]
+pub enum ConfigError {
+    #[error("line {0}: expected key = value")]
+    NoValue(usize),
+    #[error("unknown key: {0}")]
+    UnknownKey(String),
+    #[error("missing key: {0}")]
+    MissingKey(&'static str),
+    #[error("bad number for {key}")]
+    BadNumber { key: String, source: ParseIntError },
+}

-pub fn parse_config(text: &str) -> Result<Config, String> {
+fn number(key: &str, value: &str) -> Result<u32, ConfigError> {
+    value.parse().map_err(|source| ConfigError::BadNumber { key: key.to_string(), source })
+}
+
+pub fn parse_config(text: &str) -> Result<Config, ConfigError> {
     let (mut name, mut level, mut gold) = (None, None, 0);
-    for line in text.lines() {
+    for (i, line) in text.lines().enumerate() {
@@ fn parse_config
         }
-        let (key, value) = line.split_once('=').ok_or(PROBLEM)?;
-        let value = value.trim();
-        match key.trim() {
+        let (key, value) = line.split_once('=').ok_or(ConfigError::NoValue(i + 1))?;
+        let (key, value) = (key.trim(), value.trim());
+        match key {
             "name" => name = Some(value.to_string()),
-            "level" => level = Some(value.parse().map_err(|_| PROBLEM)?),
-            "gold" => gold = value.parse().map_err(|_| PROBLEM)?,
-            _ => return Err(PROBLEM.to_string()),
+            "level" => level = Some(number(key, value)?),
+            "gold" => gold = number(key, value)?,
+            _ => return Err(ConfigError::UnknownKey(key.to_string())),
         }
     }
-    Ok(Config { name: name.ok_or(PROBLEM)?, level: level.ok_or(PROBLEM)?, gold })
+    let name = name.ok_or(ConfigError::MissingKey("name"))?;
+    let level = level.ok_or(ConfigError::MissingKey("level"))?;
+    Ok(Config { name, level, gold })
 }

-pub fn load(_file: &str, text: &str) -> Result<Config, String> {
+fn check(text: &str) -> anyhow::Result<Config> {
     let config = parse_config(text)?;
-    if config.level > 99 {
-        return Err(PROBLEM.to_string());
-    }
+    ensure!((1..=99).contains(&config.level), "level {} is out of range, 1 to 99", config.level);
     Ok(config)
 }
+
+pub fn load(file: &str, text: &str) -> anyhow::Result<Config> {
+    check(text).with_context(|| format!("loading {file}"))
+}
```

## Quiz

A library function fails deep inside of your program. Who should add "loading hero.cfg"?

- [ ] the library, in its error type
- [x] the program, at the place where it knows the file
- [ ] nobody, the first error is enough
- [ ] the operating system

The library only knows the text. Your program knows the name of the file, so it can add it.
