---
skill: thiserror | `#[error("...")]` writes the text of an error type for you.
crates: thiserror
uses: costs.rs
---
# Errors with a Helper

> In region 7 you wrote every error by hand. Now you let a crate do this work.

The crate `thiserror` writes `Display` and `Error` for you. You only write the message:

```rust
use thiserror::Error;

#[derive(Debug, Error)]
pub enum DoorError {
    #[error("the door is locked")]
    Locked,
    #[error("too heavy, {weight} kg")]
    TooHeavy { weight: u32 },
    #[error("no door called {0}")]
    Missing(String),
}

println!("{}", DoorError::TooHeavy { weight: 90 });
println!("{} {}", DoorError::Locked, DoorError::Missing("west".into()));
```

Named fields go in by name, the others by position: `{0}`.

The result is a normal error type. `thiserror` only writes the code for you.

## Task

Give every `ShopError` its message: "need 40 gold, have 12" and "unknown item: dragon".

## Checks

```checks
buying
    buy("potion", 10, true) == Ok(5)
    buy("potion", 10, false) == Err(ShopError::Closed)

messages
    ShopError::Closed.to_string() == "the shop is closed"
    buy("sword", 12, true).unwrap_err().to_string() == "need 40 gold, have 12"
    buy("dragon", 99, true).unwrap_err().to_string() == "unknown item: dragon"

is_a_real_error
    let boxed: Box<dyn std::error::Error> = Box::new(ShopError::Closed);
    boxed.to_string() == "the shop is closed"
```

## Hints

- Every variant needs its `#[error("...")]`.
- `#[error("need {needed} gold, have {have}")]`
- `#[error("unknown item: {0}")]`

## Solution

```diff src/lib.rs
 pub enum ShopError {
     #[error("the shop is closed")]
     Closed,
-    NotEnoughGold {
-        needed: u32,
-        have: u32,
-    },
+    #[error("need {needed} gold, have {have}")]
+    NotEnoughGold { needed: u32, have: u32 },
+    #[error("unknown item: {0}")]
```

## Quiz

What does `thiserror` cost you while the program runs?

- [ ] a bit of memory for each error
- [x] nothing, it only writes code you would have written
- [ ] it logs every error
- [ ] each error becomes a `Box`

`thiserror` works only while you build the program. The result is the same code as in region 7.
