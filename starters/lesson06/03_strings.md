---
skill: Bytes and characters | `len` counts bytes. `chars().count()` counts characters.
---
# Letters and Bytes

> A writer copies letters from many languages. Some letters need one byte, others need four. So it isn't easy to count them.

Text in Rust is UTF-8. One character takes 1 to 4 bytes:

```rust
let word = "héllo";
println!("{} bytes, {} characters", word.len(), word.chars().count());
```

```output
6 bytes, 5 characters
```

So `word[0]` doesn't compile: Rust doesn't know if you want a byte or a character. `word.chars().next()` gives you the first character, as an `Option`.

You can make a text step by step:

```rust
let mut out = String::new();
for c in "abc".chars().rev() {
    out.push(c);
}
for word in " to  the moon ".split_whitespace() {
    out.push_str(word);
}
println!("{out}");
```

`'q'.to_ascii_uppercase()` gives `'Q'`.

## Task

1. `initial` returns the first character, or `'?'` for empty text.
2. `rune_count` should count characters.
3. `reverse` returns the text backwards.
4. `acronym`: "portable network graphics" becomes "PNG".

## Checks

```checks
initials
    initial("Ferris") == 'F'
    initial("Émile") == 'É'
    initial("") == '?'

counting
    rune_count("crab") == 4
    rune_count("🦀 crab") == 6
    rune_count("héllo") == 5

reversing
    reverse("stressed") == "desserts"
    reverse("añb") == "bña"

acronyms
    acronym("portable network graphics") == "PNG"
    acronym("  rust   is fun ") == "RIF"
```

## Hints

- `name.chars().next().unwrap_or('?')`
- `s.chars().count()`
- `let mut out = String::new(); for c in s.chars().rev() { out.push(c); } out`
- For each word: `if let Some(c) = word.chars().next() { out.push(c.to_ascii_uppercase()); }`

## Solution

```diff
 fn initial(name: &str) -> char {
-    name[0]
+    name.chars().next().unwrap_or('?')
@@
 fn rune_count(s: &str) -> usize {
-    s.len()
+    s.chars().count()
@@
 fn reverse(s: &str) -> String {
-    todo!()
+    let mut out = String::new();
+    for c in s.chars().rev() {
+        out.push(c);
+    }
+    out
@@
 fn acronym(phrase: &str) -> String {
-    todo!()
+    let mut out = String::new();
+    for word in phrase.split_whitespace() {
+        if let Some(c) = word.chars().next() {
+            out.push(c.to_ascii_uppercase());
+        }
+    }
+    out
```

## Quiz

What does this print?

```rust
let s = "añb";
println!("{} {}", s.len(), s.chars().count());
```

- [ ] `3 3`
- [x] `4 3`
- [ ] `3 4`
- [ ] `4 4`

`ñ` takes two bytes. `len` counts bytes, `chars().count()` counts characters.
