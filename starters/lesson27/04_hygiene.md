---
skill: Hygiene | A name from inside a macro can't mix with your names.
---
# Hygiene

> A good macro doesn't change your variables, and you can use it everywhere. These two macros have a problem with that.

If a macro makes a new name, you can't see this name from outside. So this is safe, even if you have your own `tmp`:

```rust
macro_rules! swap {
    ($a:ident, $b:ident) => {
        let tmp = $a;
        $a = $b;
        $b = tmp;
    };
}

let tmp = "mine";
let (mut left, mut right) = (1, 2);
swap!(left, right);
println!("{left} {right} {tmp}");
```

This is called **hygiene**. So if the macro should make a variable for you, you have to give it the name.

You also can't use a macro outside of its module. `pub(crate) use` changes that:

```rust
mod tools {
    macro_rules! hammer {
        () => {
            "bang"
        };
    }
    pub(crate) use hammer;
}

println!("{}", tools::hammer!());
```

## Task

1. `bind!(gold = 5)` should make a variable called `gold`. But it makes one called `power`, and you can't use it.
2. `spells::bolt!` has to work outside of its module.

## Checks

```checks
swapping_is_clean
    let tmp = "mine";
    let (mut a, mut b) = (1, 2);
    swap!(a, b);
    (a, b, tmp) == (2, 1, "mine")

binding
    bind!(power = 5);
    bind!(mana = power * 2);
    power + mana == 15

bolts
    spells::bolt!("the slime") == "⚡ the slime takes 10 damage"
```

## Hints

- The name comes from the caller, so use it: `let $name = $value;`
- Below the macro, still inside of `mod spells`: `pub(crate) use bolt;`

## Solution

```diff
@@ macro_rules! bind
     ($name:ident = $value:expr) => {
-        let power = $value;
+        let $name = $value;
@@
 mod spells {
     macro_rules! bolt {
         ($target:expr) => {
             format!("⚡ {} takes {} damage", $target, 10)
         };
     }
+    pub(crate) use bolt;
```

## Quiz

A macro makes a `let tmp = ...;`, and you have a `tmp` too. What happens to yours?

- [ ] it is overwritten
- [ ] it doesn't compile, the name is there twice
- [x] nothing, because they are two different variables
- [ ] it can be different every time

For Rust, a name from a macro is different from your name, even if both look the same.
