---
skill: dbg! | `dbg!` prints a value with its line and gives it back.
golden: without for
---
# Look Inside with dbg!

> The program says that the average level of the party is 7. But Lumi alone has level 30. Somewhere a number gets lost.

If you don't know where the bug is, look at the values. `dbg!` prints a value with its line and its code, and then **returns it**. So you can put it around every value:

```rust
let price = dbg!(3 * 4) + 1;
let words: Vec<&str> = "a b".split(' ').inspect(|word| eprintln!("got {word}")).collect();
println!("{price} {}", words.len());
```

```text
[src/main.rs:1:13] 3 * 4 = 12
got a
got b
13 2
```

- `dbg!` and `eprintln!` write to `stderr`. So they don't change the real output.
- Don't look everywhere. First check a value in the middle of the program. If it is right, the bug comes after it.

Be careful with default values. `unwrap_or(0)` turns an error into a 0, and you don't see it.

## Task

There are **two** bugs. Find them and fix them. Then remove your `dbg!`.

```output
levels: [12, 30, 7, 21]
average: 17.5
```

## Hints

- Put a `dbg!` around `entry.split(':').nth(1)`. Look closely at Lumi.
- `" 30"` has a space, so `parse` fails. Call `.trim()` before `.parse()`.
- The second bug is in `average`. Which hero is missing in `levels[1..]`?

## Solution

```diff
 fn level(entry: &str) -> u32 {
-    entry.split(':').nth(1).unwrap_or("0").parse().unwrap_or(0)
+    entry.split(':').nth(1).unwrap_or("0").trim().parse().unwrap_or(0)
@@
 fn average(levels: &[u32]) -> f64 {
-    let sum: u32 = levels[1..].iter().sum();
+    let sum: u32 = levels.iter().sum();
```

## Quiz

What does `dbg!(x + 1)` return?

- [ ] it doesn't compile
- [x] the value of `x + 1`, and it also prints it
- [ ] always `()`
- [ ] a text

So you can use it in the middle of a calculation. Remove it at the end. `cargo clippy -- -W clippy::dbg_macro` finds every `dbg!` that you forgot.
