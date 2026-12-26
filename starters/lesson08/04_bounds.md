---
skill: Trait bounds | `T: Display` says what the type has to be able to do.
uses: creatures.rs
---
# Promise First

> A rule of the Academy: a type has to promise something before you can use it.

Such a promise is called a **trait bound**. There are three ways to write it. They mean the same:

```rust
use std::fmt::Display;

fn one<T: Display>(x: T) -> String {
    format!("[{x}]")
}

fn two(x: impl Display) -> String {
    format!("[{x}]")
}

fn three<T>(x: T) -> String
where
    T: Display,
{
    format!("[{x}]")
}

println!("{} {} {}", one(1), two('b'), three("c"));
```

With `+` you ask for several traits: `T: Display + Clone`. It also works with your own traits: `&impl Creature`.

| Bound | Allows |
|---|---|
| `Display` | `{}` |
| `Debug` | `{:?}` |
| `Clone` | `.clone()` |
| `PartialEq` | `==` |
| `PartialOrd` | `<` and `>` |

## Task

The creatures are in the file `creatures.rs`: a `Cat`, and a group of `Frogs`.

1. In `banner`, `twins` and `compare`, one bound is missing. The compiler tells you which one.
2. `loudest` returns the name of the louder creature. If both are equal, it is the first one.

## Checks

```checks
banners
    banner(7) == "<<7>>"
    banner("hi") == "<<hi>>"

twin_values
    twins(String::from("x")) == (String::from("x"), String::from("x"))

reports
    report(&Cat) == "a cat: 20"

comparing
    compare(1, 1) == "1 vs 1: true"
    compare("a", "b") == "\"a\" vs \"b\": false"

loudness
    loudest(&Cat, &Frogs { count: 9 }) == "9 frogs"
    loudest(&Frogs { count: 9 }, &Cat) == "9 frogs"
    loudest(&Cat, &Frogs { count: 4 }) == "a cat"
    loudest(&Frogs { count: 4 }, &Cat) == "4 frogs"
```

## Hints

- `fn banner<T: Display>(value: T)` and `fn twins<T: Clone>(value: T)`
- `compare` uses `==`, so it needs `A: Debug + PartialEq`.
- `if b.volume() > a.volume() { b.name() } else { a.name() }`

## Solution

```diff
 mod creatures;

 use creatures::{Cat, Creature, Frogs};
 use std::fmt::Debug;
 use std::fmt::Display;

-fn banner<T>(value: T) -> String {
+fn banner<T: Display>(value: T) -> String {
@@
-fn twins<T>(value: T) -> (T, T) {
+fn twins<T: Clone>(value: T) -> (T, T) {
@@
 fn compare<A>(a: A, b: A) -> String
 where
-    A: Debug,
+    A: Debug + PartialEq,
@@
 fn loudest(a: &impl Creature, b: &impl Creature) -> String {
-    todo!()
+    if b.volume() > a.volume() { b.name() } else { a.name() }
```

## Quiz

Why does Rust make you write `T: Clone`, when it can see the `.clone()` in the body?

- [ ] bounds make the function faster
- [x] the signature is a promise: callers see what they need without reading the body
- [ ] `.clone()` exists for every type
- [ ] it only does so in debug builds

The caller reads only the first line of a function. If you need a new bound, you have to change that line, and everybody sees it.
