---
skill: Structs that borrow | A struct with a reference can't outlive its text.
golden: with .map_or
---
# Bookmarks

> A bookmark is not a copy of the page. It only shows you where the page is. Without the book, the bookmark is useless.

A struct can have a reference in it. Then it needs a lifetime, because the struct can't exist longer than the text:

```rust
struct Quote<'a> {
    text: &'a str,
}

impl<'a> Quote<'a> {
    fn text(&self) -> &'a str {
        self.text
    }
}

fn opening(book: &str) -> Quote<'_> {
    Quote { text: &book[..14] }
}

let novel = String::from("Call me Ferris. Some years ago...");
println!("{}", opening(&novel).text());
```

- You always write the `impl` like this: `impl<'a> Quote<'a>`.
- `Quote<'_>` means: there is a lifetime here, and Rust finds it with its two rules.

Why do you need this? Because Rust copies nothing here. A program can take a big file apart, and all parts only point into the file.

## Task

1. `Bookmark` needs a lifetime, and the `impl` block needs it, too.
2. `first_sentence` returns a bookmark on page 1. The passage goes up to the first `.` and includes it. Without a `.` it is the whole text.

## Checks

```checks
bookmarks
    let book = String::from("It was a dark night. The crab walked on.");
    let mark = Bookmark { page: 7, passage: &book[21..] };
    mark.passage() == "The crab walked on."
    mark.word_count() == 4

sentences
    let book = String::from("It was a dark night. The crab walked on.");
    let mark = first_sentence(&book);
    mark.passage() == "It was a dark night."
    mark.page == 1
    first_sentence("no dot here").passage() == "no dot here"
```

## Hints

- `struct Bookmark<'a> { page: u32, passage: &'a str }`
- `impl<'a> Bookmark<'a> {`
- `let end = text.find('.').map_or(text.len(), |i| i + 1);` and then `Bookmark { page: 1, passage: &text[..end] }`

## Solution

```diff
-struct Bookmark {
+struct Bookmark<'a> {
     page: u32,
-    passage: &str,
+    passage: &'a str,
 }

-impl Bookmark {
-    fn passage(&self) -> &str {
+impl<'a> Bookmark<'a> {
+    fn passage(&self) -> &'a str {
@@
 fn first_sentence(text: &str) -> Bookmark<'_> {
-    todo!()
+    let end = text.find('.').map_or(text.len(), |i| i + 1);
+    Bookmark { page: 1, passage: &text[..end] }
```

## Quiz

What does the `'a` in `struct Quote<'a> { text: &'a str }` make sure of?

- [ ] the quote owns its text
- [x] no quote can outlive its text
- [ ] the text is copied into the quote
- [ ] a quote lives until the program ends

If you delete the text while a quote still uses it, the program doesn't compile.
