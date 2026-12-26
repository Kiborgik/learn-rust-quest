---
skill: Library crates | Put the code into a library and keep `main` small.
tests: tests/books.rs
---
# The Library Crate

> Other programs want to use your list of books, too. So you move it into a library.

A project can be a program **and** a library:

```text
src/lib.rs       the library, with the real work
src/main.rs      a small program that uses it
tests/books.rs   tests that use it from outside
```

`main.rs` and the tests use the library by its name. They only see what is `pub`:

```text
use l13_04_library::catalog::find;
```

In the name, a `-` becomes a `_`.

Most Rust projects look like this: a small `main.rs`, and everything else in the library. You can't test a `main`, but you can test a library.

## Task

1. The program and the tests can't use the module `catalog`. Fix this in `lib.rs`.
2. Write `find` in `src/catalog.rs`. It returns the first book whose title starts with `prefix`.

## Checks

```checks
use l13_04_library::catalog::{BOOKS, find};

finds_by_prefix
    find("The Crab").unwrap().pages == 120
    find("Borrow").unwrap().title == "Borrowing for Beginners"

first_match_wins
    find("The").unwrap().title == "The Crab Codex"

missing
    find("Unsafe") == None
    find("the crab") == None

catalog_size
    BOOKS.len() == 3
```

## Hints

- `pub mod catalog;`
- `BOOKS.iter().find(|book| book.title.starts_with(prefix))`

## Solution

```diff src/lib.rs
-mod catalog;
+pub mod catalog;
```

```diff src/catalog.rs
 pub fn find(prefix: &str) -> Option<&'static Book> {
-    todo!()
+    BOOKS.iter().find(|book| book.title.starts_with(prefix))
```

## Quiz

Your project is called `dice-tower`. How does a test in `tests/` get to its `roll` function?

- [ ] `use dice-tower::roll;`
- [ ] `use crate::roll;`
- [x] `use dice_tower::roll;`
- [ ] `mod dice_tower;`

A file in `tests/` is a program of its own, so `crate` would mean the test itself. And a name in the code can't have a `-`.
