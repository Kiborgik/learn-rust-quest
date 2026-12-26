---
skill: Shadowing | `let` again makes a new variable, even with another type.
ban: mut
---
# Shadow of the Scroll

> A messenger brings your new level, written as text. You need a number.

Use `let` again with the same name, and you get a **new** variable that hides the old one. This is called **shadowing**. The new variable can have another type.

```rust
let spaces = "   ";
let spaces = spaces.len();
println!("{spaces}");
```

`mut` is different. With `mut` you change the value of one variable, and the type stays the same.

`parse` turns text into a number. There are many number types, so say which one you want:

```rust
let n: i32 = "42".parse().expect("not a number");
let m = " 7 ".trim().parse::<u8>().expect("not a number");
println!("{n} {m}");
```

`trim` cuts the spaces off both ends. `expect` stops the program with your message if the text is not a number.

## Task

Make it print:

```output
Level up! You are now level 8
```

Don't use `mut`.

## Hints

- "expected `&str`, found `u32`" means: the text becomes a number, so the type changes.
- Write `let` again, on both lines: `let level = level.trim()...`

## Solution

```diff
 fn main() {
     let level = " 7 ";

-    level = level.trim().parse::<u32>().expect("the scroll is unreadable");
+    let level = level.trim().parse::<u32>().expect("the scroll is unreadable");

-    level = level + 1;
+    let level = level + 1;
```

## Quiz

What does this print?

```rust
let x = 2;
{
    let x = x * 10;
    println!("inner: {x}");
}
println!("outer: {x}");
```

- [ ] `inner: 20`, then `outer: 20`
- [x] `inner: 20`, then `outer: 2`
- [ ] `inner: 2`, then `outer: 2`
- [ ] nothing, it doesn't compile

The inner `x` is a new variable. It is gone after the `}`. The first `x` never changed.