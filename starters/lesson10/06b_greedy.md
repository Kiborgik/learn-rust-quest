---
skill: Precise capturing | `use<'a>` says what an `impl Trait` still borrows.
---
# The Greedy Librarian

> You borrow one book. But the librarian thinks that you also borrowed your own pencil. You have to explain it to him.

If a function returns an `impl Trait`, you don't see the real type. So Rust thinks that the result borrows from **all** references in the parameters.

```rust,compile_fail
fn long_words<'t>(text: &'t str, min: &usize) -> impl Iterator<Item = &'t str> {
    let min = *min;
    text.split(' ').filter(move |word| word.len() > min)
}

let text = String::from("be kind and brave");
let hits = {
    let min = 3;
    long_words(&text, &min)
};
println!("{}", hits.count());
```

The compiler says: "`min` does not live long enough." But the closure has its own copy of the number and doesn't need `min`. With `use<...>` you say which lifetimes the result really needs:

```rust
fn long_words<'t>(text: &'t str, min: &usize) -> impl Iterator<Item = &'t str> + use<'t> {
    let min = *min;
    text.split(' ').filter(move |word| word.len() > min)
}

println!("{}", long_words("be kind and brave", &3).count());
```

`use<'t>` means: the result needs only `'t`. `use<>` means: it needs no reference at all. In older editions of Rust this was different, so be careful with old answers on the web.

There is another problem. `title.to_uppercase()` makes a new text, and this text is gone at the end of the line. `.chars()` only borrows it. `.into_chars()` takes the text and keeps it.

## Task

1. `lines_with` returns lines of the book. It doesn't need the word anymore.
2. `page_numbers` returns only numbers. It needs no reference.
3. `letters` borrows from a text that is gone. And the result should not need the title anymore.

## Checks

```checks
the_word_can_end_earlier
    let book = String::from("Be kind.\nRest.\nBe brave.");
    let hits = {
        let word = String::from("BE");
        lines_with(&book, &word)
    };
    hits.collect::<Vec<_>>() == ["Be kind.", "Be brave."]

the_last_page_can_end_earlier
    let pages = {
        let last = 4;
        page_numbers(&last)
    };
    pages.sum::<u32>() == 10

the_title_can_end_earlier
    let sign = {
        let title = String::from("Grüße!");
        letters(&title)
    };
    sign.collect::<String>() == "GRÜSSE"
```

## Hints

- The compiler writes it down for you. Look for the line with the `+++`.
- `fn lines_with<'t>(book: &'t str, word: &str) -> impl Iterator<Item = &'t str> + use<'t>`
- `fn page_numbers(last: &u32) -> impl Iterator<Item = u32> + use<>`
- `title.to_uppercase().into_chars().filter(|c| c.is_alphabetic())`, and `use<>` here as well.

## Solution

```diff
-fn lines_with<'t>(book: &'t str, word: &str) -> impl Iterator<Item = &'t str> {
+fn lines_with<'t>(book: &'t str, word: &str) -> impl Iterator<Item = &'t str> + use<'t> {
@@
-fn page_numbers(last: &u32) -> impl Iterator<Item = u32> {
+fn page_numbers(last: &u32) -> impl Iterator<Item = u32> + use<> {
@@
-fn letters(title: &str) -> impl Iterator<Item = char> {
-    title.to_uppercase().chars().filter(|c| c.is_alphabetic())
+fn letters(title: &str) -> impl Iterator<Item = char> + use<> {
+    title.to_uppercase().into_chars().filter(|c| c.is_alphabetic())
```

## Quiz

What happens if `y` is gone, but somebody still uses the result?

```rust
fn first_letters<'a>(x: &'a str, y: &str) -> impl Iterator<Item = char> + use<'a> {
    let count = y.len();
    x.chars().take(count)
}
```

- [x] nothing, the result only holds on to `x`
- [ ] it doesn't compile
- [ ] the result is empty
- [ ] it panics

`use<'a>` lists all lifetimes that the result needs. `y` is not in the list. Rust checks this: if the result still used `y`, the function wouldn't compile.
