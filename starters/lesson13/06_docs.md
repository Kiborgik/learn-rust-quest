---
skill: Doc comments | The examples in `///` comments are tests, too.
---
# Scrolls of Documentation

> Every tool in the workshop has a page with examples. If an example is wrong, you see it at once.

A comment with **three** slashes is documentation. `cargo doc --open` makes a website from it. All pages on docs.rs are made like this.

The examples in it are **tests**, too. `cargo test` runs them, so you notice when an example is wrong:

```text
/// Adds two numbers.
///
/// ```
/// use my_crate::add;
/// assert_eq!(add(2, 3), 5);
/// ```
pub fn add(a: i32, b: i32) -> i32 { a + b }
```

Each example is a small program. It uses your library from outside, so it needs a `use`.

## Task

1. The **example** of `split_loot` is broken. Fix the example.
2. The **function** `title_case` doesn't do what its example shows. Fix the function.

## Hints

- The example can't find `split_loot`. It has to import it.
- Add the line `/// use l13_06_docs::split_loot;` as the first one in the example.
- `title_case` only changes the first word. Do it for each word: `text.split(' ').map(...).collect::<Vec<_>>().join(" ")`

## Solution

```diff src/lib.rs
 /// Splits gold evenly between heroes. Returns (each hero's share, leftover).
 ///
 /// ```
+/// use l13_06_docs::split_loot;
@@
 pub fn title_case(text: &str) -> String {
-    let mut chars = text.chars();
-    match chars.next() {
-        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
-        None => String::new(),
-    }
+    let capital = |word: &str| {
+        let mut chars = word.chars();
+        match chars.next() {
+            Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
+            None => String::new(),
+        }
+    };
+    text.split(' ').map(capital).collect::<Vec<_>>().join(" ")
```

## Quiz

Why are examples in the docs run as tests?

- [ ] it makes the docs load faster
- [x] so an example that no longer works fails the build
- [ ] because comments are slower than code
- [ ] so you don't need other tests

On many websites, the examples are old and don't work anymore. With `cargo test` you find such an example at once.
