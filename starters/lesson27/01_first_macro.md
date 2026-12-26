---
skill: Macro rules | A macro replaces its pattern with code before Rust checks types.
---
# First Incantation

> A macro is a spell that writes code. Your first one should square a number, but it doesn't work yet.

A macro is a list of rules. On the left side there is a pattern. On the right side there is the code that replaces it:

```rust
macro_rules! greet {
    () => {
        println!("hello!")
    };
    ($name:expr) => {
        println!("hello, {}!", $name)
    };
}

greet!();
greet!("Ferris");
```

Rust does this before it checks the types. So a macro like `println!` can take any number of arguments. A function can't.

Two things are important:

- **Order.** A macro only exists **below** the place where you define it.
- **Copies.** Rust copies the argument into the code. If it is there twice, it **runs** twice.

```rust
macro_rules! twice {
    ($x:expr) => {{
        let value = $x;
        value + value
    }};
}

println!("{}", twice!(1 + 2));
```

This one is safe: it stores the value first. The outer braces belong to the rule, the inner ones are a normal block.

## Task

1. `square!` is used before it exists.
2. `square!(roll())` rolls the dice twice. Once is enough.

## Checks

```checks
squares
    tiles(7) == 49
    square!(2 + 3) == 25
    square!(1.5) == 2.25

rolls_once
    let mut rolls = 0;
    let mut roll = || {
        rolls += 1;
        4
    };
    square!(roll()) == 16
    assert_eq!(rolls, 1, "the dice were rolled {rolls} times");
```

## Hints

- Move the whole `macro_rules!` block to the top of the file.
- `$x * $x` copies `roll()` to two places. Store the value first: `let value = $x;`
- A block with a value needs both pairs of braces: `=> {{ ... }};`

## Solution

```diff
+macro_rules! square {
+    ($x:expr) => {{
+        let value = $x;
+        value * value
+    }};
+}
+
 fn tiles(side: u32) -> u32 {
@@
-
-macro_rules! square {
-    ($x:expr) => {
-        $x * $x
-    };
-}
```

## Quiz

`twice!` is written as `$x + $x`. How often does `twice!(roll())` call `roll`?

- [ ] once
- [x] twice
- [ ] never
- [ ] it doesn't compile

The macro copies your argument to both places. So `roll` runs two times.
