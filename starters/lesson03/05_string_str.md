---
skill: Two kinds of text | A `String` owns its text. A `&str` only looks at it.
---
# Scrolls and Walls

> A scroll (`String`) is yours, so you can write on it. Text on a wall (`&str`) is different: you can read it, but you can't change it.

| Type | What it is |
|---|---|
| `String` | text you own, it can grow |
| `&str` | text that you only look at. It belongs to somebody else |

Text in quotes is a `&str`. Here is how you get from one to the other:

```rust
let carved: &str = "Sir";
let mut scroll: String = carved.to_string();
scroll.push_str(" Ferris");
let view: &str = &scroll;
let title = format!("{view} the {}", "Brave");
println!("{title}");
```

- Functions that **read** text should take `&str`. It accepts `"text"` and `&String`.
- Functions that **make** text return a `String`.
- `"a" + "b"` is an error, because neither side has memory for the result. Use `format!`.

## Task

Fix the three functions.

## Checks

```checks
shouting
    shout("ferris") == "FERRIS!"
    let owned = String::from("crab");
    shout(&owned) == "CRAB!"

titles
    make_title("Ferris") == "Sir Ferris"

scrolls
    let mut s = new_scroll();
    s.push_str(" (signed)");
    s == "Blank scroll (signed)"
```

## Hints

- `shout` should also accept text in quotes: `name: &str`
- `format!("Sir {name}")` builds the title.
- `new_scroll` has to return a `String`: `"Blank scroll".to_string()`

## Solution

```diff
-fn shout(name: &String) -> String {
+fn shout(name: &str) -> String {
@@
 fn make_title(name: &str) -> String {
-    "Sir " + name
+    format!("Sir {name}")
@@
 fn new_scroll() -> String {
-    "Blank scroll"
+    "Blank scroll".to_string()
```

## Quiz

A function only reads some text. Why is `&str` a better parameter than `&String`?

- [ ] it is faster to type
- [x] it takes `"text"`, a `&String`, and a part of a `String`
- [ ] it lets the function change the text
- [ ] `&String` moves the text

Rust turns a `&String` into a `&str` by itself, but not the other way. So a function with `&str` accepts more.
