---
skill: Text without copies | A `&str` is only an address and a length.
uses: scales.rs tally.rs
---
# Borrow the Text

> "Which barrel is the heaviest?" asks the master. One worker carries every barrel to her. Another worker only points at one and says: "That one."

`.to_string()` makes a copy, and each copy is an allocation. If you only read the text, use a `&str`. It **points** to a part of the text that is already there:

```rust
fn first_word(text: &str) -> &str {
    text.split(' ').next().unwrap_or("")
}

let song = String::from("fish frog bird");
println!("{}", first_word(&song));
```

This needs no copy and no allocation. Rust checks that the text lives long enough.

You can also use a `&str` as a key. In a `HashMap<&str, u32>`, the keys point to your text. Only the table itself needs memory.

You only need a `String` if the value has to live **longer** than the text.

## Task

1. `longest` returns the longest word. If two words have the same length, it returns the first one. Change it, so that it needs no allocation.
2. `count_words` counts every word. It may use 5 allocations, for the table.

## Checks

```checks
use tally::count;

still_right
    longest("a tiny dragon ate") == "dragon"
    longest("same size") == "same"
    longest("") == ""
    let counts = count_words("fish frog fish");
    (counts["fish"], counts["frog"], counts.len()) == (2, 1, 2)

longest_without_allocations
    let text = "one two three four five six seven".repeat(50);
    let (_, copies) = count(|| longest(&text).len());
    println!("{copies} allocations. You don't need any.");
    copies == 0

counting_without_copies
    let text = "fish frog fish bird ".repeat(200);
    let (different, copies) = count(|| count_words(text.trim_end()).len());
    println!("{copies} allocations. 5 are allowed.");
    different == 3
    copies <= 5
```

## Hints

- `longest` returns a `&str`, and `best` starts with `""`.
- Remove every `.to_string()`.
- `count_words` returns a `HashMap<&str, u32>`.

## Solution

```diff
 mod tally;

 use std::collections::HashMap;

-fn longest(text: &str) -> String {
-    let mut best = String::new();
+fn longest(text: &str) -> &str {
+    let mut best = "";
     for word in text.split(' ') {
-        let word = word.to_string();
@@
-fn count_words(text: &str) -> HashMap<String, u32> {
+fn count_words(text: &str) -> HashMap<&str, u32> {
     let mut counts = HashMap::new();
     for word in text.split(' ') {
-        *counts.entry(word.to_string()).or_insert(0) += 1;
+        *counts.entry(word).or_insert(0) += 1;
```

## Quiz

What does `&text[10..15]` cost?

- [ ] a copy of 5 letters
- [ ] a copy of the whole text
- [x] nothing, it's an address and a length
- [ ] one allocation

A `&str` is only two numbers. You can have a million of them, and the text is still there only once.
