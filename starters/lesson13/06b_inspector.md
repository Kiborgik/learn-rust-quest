---
skill: Warnings | Behind a warning there is often a bug.
ban: allow(
---
# The Inspector

> Once a month an inspector looks at the workshop and writes down what is wrong. The old smith never read these notes. Then the roof fell down.

The compiler is your inspector. A **warning** doesn't stop the build, so many people don't read it. But behind a warning there is often a bug:

| Warning | What it often means |
|---|---|
| unused variable | you calculated a value, and then used another one |
| unused result that must be used | an error happened, and your program ignores it |
| unreachable pattern | this arm never runs |

With `#![deny(unused)]` at the top of a crate, these warnings become errors. In a real project, do this only on the build server: `cargo clippy -- -D warnings`. Clippy is a second inspector. It knows hundreds of good tips.

Sometimes a warning is wrong for your code. Then you turn it off for this one place, and write the reason:

```rust
#[expect(unused_variables, reason = "the king has no title yet")]
fn greet(name: &str, title: &str) -> String {
    format!("Hello, {name}")
}

println!("{}", greet("Ferris", "Sir"));
```

`#[allow(...)]` turns a warning off forever. `#[expect(...)]` is better: it tells you when you don't need the line anymore.

## Task

The inspector found five things in `src/lib.rs`. Four of them are bugs. Fix the **bug**, don't only hide the warning.

The fifth one is not a bug. The museum wants the old function for its old sign. Keep the function, and use `#[expect(...)]`. `allow` is not allowed.

## Checks

```checks
names_for_files
    file_name("Rusty Blade") == "rusty_blade"
    file_name("rope") == "rope"

prices
    (price("sword"), price("crown"), price("spoon")) == (50, 900, 10)

with_a_discount
    total(&[100, 100], 10) == 180
    total(&[], 50) == 0

a_bill
    let mut page = Vec::new();
    print_bill(&mut page, 180).unwrap();
    page == b"Total: 180 gold\n"

a_failed_write_is_an_error
    let full: &mut [u8] = &mut [];
    print_bill(full, 180).is_err()

the_old_sign
    museum_sign(1400) == "2 pounds"
```

## Hints

- `replace` returns a **new** text, but the code doesn't use it. And `_ => 10` fits everything, so the arm for the crown never runs.
- `total` calculates `reduced`, but returns `sum`.
- `writeln!` returns a `Result`. Put a `?` behind it, or return it.
- Above `museum_sign`: `#[expect(deprecated, reason = "the sign is 200 years old")]`

## Solution

```diff src/lib.rs
 pub fn file_name(item: &str) -> String {
     let name = item.to_lowercase();
-    name.replace(' ', "_");
-    name
+    name.replace(' ', "_")
@@
 pub fn price(item: &str) -> u32 {
     match item {
         "sword" => 50,
-        _ => 10,
         "crown" => 900,
+        _ => 10,
@@
 pub fn total(prices: &[u32], discount: u32) -> u32 {
     let sum: u32 = prices.iter().sum();
-    let reduced = sum - sum * discount / 100;
-    sum
+    sum - sum * discount / 100
@@
 pub fn print_bill(mut out: impl Write, total: u32) -> io::Result<()> {
-    writeln!(out, "Total: {total} gold");
+    writeln!(out, "Total: {total} gold")?;
@@ fn print_bill
     Ok(())
 }

+#[expect(deprecated, reason = "the sign is 200 years old")]
```

## Quiz

Why is `#[expect(...)]` better than `#[allow(...)]`?

- [ ] it makes the build faster
- [x] it tells you when the exception isn't needed anymore
- [ ] it works for the whole project at once
- [ ] only `expect` can have a reason

An `allow` can stay in the code for years and hide the next bug. If an `expect` has nothing to do anymore, the compiler warns you.
