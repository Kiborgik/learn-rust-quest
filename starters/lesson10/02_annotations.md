---
skill: Lifetimes | `'a` says which input the result borrows from.
---
# Name the Lifetime

> Every book that leaves the library gets a stamp. The stamp says from which shelf it comes.

This function doesn't compile:

```rust,compile_fail
fn longer(a: &str, b: &str) -> &str {
    if a.len() >= b.len() { a } else { b }
}
```

Does the result come from `a` or from `b`? Rust can't know it. But it is important, because you can use the result only while that text exists. So you give the **lifetime** a name. The name starts with a `'`:

```rust
fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

println!("{}", longer("fire", "ice"));
```

`'a` means: you can use the result while both `a` and `b` exist.

If the result never comes from `b`, don't write `'a` at `b`. Then `b` can go away earlier.

A lifetime doesn't make a value live longer. It only tells Rust where the result comes from. Then Rust can check every call.

## Task

1. Write the lifetimes for `stronger` and `first_rune`. The result of `first_rune` comes from the spell, never from the rune.
2. `pick` always returns the first text. But its lifetimes say that the result can also come from the second one. So a test doesn't compile.

## Checks

```checks
strength
    stronger("fire", "ice") == "fire"
    stronger("ice", "storm") == "storm"

runes
    first_rune("old mighty magic", "mi") == "mighty"
    first_rune("old magic", "zz") == ""

the_second_text_can_end_earlier
    let keep = String::from("crown");
    let result;
    {
        let temp = String::from("rubble");
        result = pick(&keep, &temp);
    }
    result == "crown"
```

## Hints

- `fn stronger<'a>(a: &'a str, b: &'a str) -> &'a str`
- `first_rune` returns a word of `spell`, never the rune: `fn first_rune<'a>(spell: &'a str, rune: &str) -> &'a str`
- `fn pick<'a>(keep: &'a str, ignore: &str) -> &'a str`

## Solution

```diff
-fn stronger(a: &str, b: &str) -> &str {
+fn stronger<'a>(a: &'a str, b: &'a str) -> &'a str {
@@
-fn first_rune(spell: &str, rune: &str) -> &str {
+fn first_rune<'a>(spell: &'a str, rune: &str) -> &'a str {
@@
-fn pick<'a>(keep: &'a str, ignore: &'a str) -> &'a str {
+fn pick<'a>(keep: &'a str, ignore: &str) -> &'a str {
```

## Quiz

What does `fn f<'a>(x: &'a str, y: &'a str) -> &'a str` promise?

- [ ] the result lives forever
- [ ] `x` and `y` are equally long
- [x] the result is good while both `x` and `y` are alive
- [ ] the result is a copy

The result can come from `x` or from `y`, so both have to exist.
