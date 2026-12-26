---
skill: Cow | A `Cow` borrows, and only owns if something changes.
---
# Borrow or Copy

> The smith makes a new blade for everybody, even if the old one is still good. This takes too much time.

Some functions often return their input without a change, and only sometimes a new text. With a `String`, you make a copy every time. A `Cow` can be both, borrowed or owned:

```rust
use std::borrow::Cow;

fn no_spaces(text: &str) -> Cow<'_, str> {
    if text.contains(' ') {
        Cow::Owned(text.replace(' ', "_"))
    } else {
        Cow::Borrowed(text)
    }
}

println!("{} {}", no_spaces("red dragon"), no_spaces("slime"));
```

- `Cow` means "clone on write". You can use it like a `&str`.
- You can also borrow a **part** of the input. `text.trim()` makes no copy.
- With `.into_owned()` you get a `String`.

You know it already: `replace_all` in region 16 returns a `Cow`.

## Task

1. `clean_name` always makes a copy. If the trimmed name has no big letters, borrow it.
2. `escape` makes a text safe for a web page: `&` becomes `&amp;`, `<` becomes `&lt;` and `>` becomes `&gt;`. If there is nothing to change, borrow the text.

## Checks

```checks
names
    matches!(clean_name("ferris"), Cow::Borrowed("ferris"))
    matches!(clean_name("  lumi \n"), Cow::Borrowed("lumi"))
    let c = clean_name("  Ferris ");
    matches!(c, Cow::Owned(_))
    c == "ferris"

escaping
    matches!(escape("plain text"), Cow::Borrowed("plain text"))
    let e = escape("<b>Gold & Glory</b>");
    matches!(e, Cow::Owned(_))
    e == "&lt;b&gt;Gold &amp; Glory&lt;/b&gt;"
```

## Hints

- `let trimmed = name.trim(); if trimmed.chars().any(char::is_uppercase) { ... } else { Cow::Borrowed(trimmed) }`
- `if !text.contains(['&', '<', '>']) { return Cow::Borrowed(text); }`
- Replace `&` **first**. Otherwise you turn `&lt;` into `&amp;lt;`.

## Solution

```diff
 pub fn clean_name(name: &str) -> Cow<'_, str> {
-    Cow::Owned(name.trim().to_lowercase())
+    let trimmed = name.trim();
+    if trimmed.chars().any(char::is_uppercase) { Cow::Owned(trimmed.to_lowercase()) } else { Cow::Borrowed(trimmed) }
@@
 pub fn escape(text: &str) -> Cow<'_, str> {
-    todo!()
+    if !text.contains(['&', '<', '>']) {
+        return Cow::Borrowed(text);
+    }
+    Cow::Owned(text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;"))
```

## Quiz

When should a function return a `Cow<str>`?

- [ ] always, it's better than `String`
- [x] when it often returns the input without a change, and only sometimes a new text
- [ ] only for very long texts
- [ ] when the caller needs a `String` anyway

If nothing changes, there is no copy. If you make a new text every time, a `String` is simpler.
