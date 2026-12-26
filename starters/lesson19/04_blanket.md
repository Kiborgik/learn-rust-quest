---
skill: Blanket impls | One `impl` can fit every type that has a certain trait.
uses: gold.rs
---
# A Blanket for Everyone

> It is cold in the palace. There is one very big blanket, and all guests fit under it.

You can write one `impl` for **all** types that have a certain trait. This is called a **blanket impl**:

```rust
use std::fmt::Display;

trait Shout {
    fn shout(&self) -> String;
}

impl<T: Display> Shout for T {
    fn shout(&self) -> String {
        format!("{self}!").to_uppercase()
    }
}

println!("{} {} {}", "hey".shout(), 5.shout(), 'x'.shout());
```

Now every type with `Display` has the method `shout`: numbers, text and your own types.

The standard library does this, too. `.to_string()` comes from such an `impl`.

But then you can't write a second `impl` for one of these types. Rust wouldn't know which one to use.

## Task

`describe` only works for `i32`. Make it work for everything that can be printed, like the `Gold` in `gold.rs` next to your file.

## Checks

```checks
struct Crab;

impl fmt::Display for Crab {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "a crab")
    }
}

everything_describes
    Crab.describe() == "<<a crab>>"
    7.describe() == "<<7>>"
    "crab".describe() == "<<crab>>"
    2.5.describe() == "<<2.5>>"
    Gold(3).describe() == "<<3g>>"
```

## Hints

- Delete the `impl` for `i32`. Rust doesn't allow both at the same time.
- `impl<T: fmt::Display> Describe for T {`, and the body stays the same.

## Solution

```diff
     fn describe(&self) -> String;
 }

-impl Describe for i32 {
+impl<T: fmt::Display> Describe for T {
```

## Quiz

You write `Display` for your type, and suddenly it has `.to_string()`. Where does that come from?

- [ ] the compiler gives it to every type
- [x] the standard library has a blanket `impl` for everything with `Display`
- [ ] `Display` and `ToString` are the same trait
- [ ] from a derive

The standard library has one `impl` of `ToString` for every type with `Display`. So your type gets the method, too.
