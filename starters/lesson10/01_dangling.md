---
skill: Dangling references | Rust never lets a reference live longer than its value.
ban: .clone()
---
# Ghost References

> There are ghosts in the library. A ghost is a reference to a book that doesn't exist anymore.

A reference to something that is gone is called **dangling**. In C it is a classic crash. In Rust it doesn't compile:

```rust,compile_fail
let r;
{
    let x = 5;
    r = &x;
}
println!("{r}");
```

`x` is deleted at the inner `}`, but `r` is used after it. The compiler says: "`x` does not live long enough."

The same happens when a function returns a reference to its own variable. Return the value itself instead:

```rust
fn haunt() -> String {
    let ghost = String::from("boo");
    ghost
}

println!("{}", haunt());
```

The **lifetime** of a reference is the time in which you can use it. Most of the time, Rust finds it by itself. In this region you learn what to do when Rust can't.

## Task

1. `summon_name` returns a reference to its own variable. Return the `String` itself.
2. In `longest_scroll`, `best` points to a text that is already gone. The text has to live longer. No `.clone()`.

## Checks

```checks
names
    summon_name(3) == "Ghost of level 3"

scrolls
    longest_scroll() == 8
```

## Hints

- `fn summon_name(level: u32) -> String`, and the last line is just `name`.
- `long` is gone at the inner `}`.
- Move `let long = ...` up, out of the inner block.

## Solution

```diff
-fn summon_name(level: u32) -> &str {
-    let name = format!("Ghost of level {level}");
-    &name
+fn summon_name(level: u32) -> String {
+    format!("Ghost of level {level}")
@@
 fn longest_scroll() -> usize {
     let short = String::from("boo");
-    let best: &String;
-    {
-        let long = String::from("BOOOOOOO");
-        best = if long.len() > short.len() { &long } else { &short };
-    }
+    let long = String::from("BOOOOOOO");
+    let best = if long.len() > short.len() { &long } else { &short };
```

## Quiz

Why does this fail?

```rust,compile_fail
fn f() -> &'static str {
    let s = String::from("x");
    &s
}
```

- [ ] a function can't return a `&str`
- [x] `s` is deleted when `f` ends, so the reference would point at nothing
- [ ] a `String` can't be borrowed as `&str`
- [ ] `s` has to be `mut`

The owner `s` is gone, so there is nothing to point to. Return the `String` itself.
