---
skill: Causes | An error can keep the error that caused it.
crates: thiserror
test crates: anyhow
---
# Chains of Cause

> The quest failed, because there was no potion. There was no potion, because the wizard slept. So a cause can have a cause, too.

An error can store the error that caused it. With `thiserror` you write `#[source]` above the field. With a loop you get all causes:

```rust
use std::error::Error as StdError;
use thiserror::Error;

#[derive(Debug, Error)]
#[error("the alchemist sleeps")]
struct Asleep;

#[derive(Debug, Error)]
#[error("no potion")]
struct NoPotion {
    #[source]
    why: Asleep,
}

let err = NoPotion { why: Asleep };
let mut current: Option<&dyn StdError> = Some(&err);
while let Some(e) = current {
    println!("{e}");
    current = e.source();
}
```

`anyhow` does this loop for you when you print with `{err:#}`.

## Task

1. `QuestFailed` has a cause, but `source()` doesn't return it. Fix this.
2. `chain_messages` returns all messages: first the message of `err`, then the message of its cause, and so on.

## Checks

```checks
fn failed() -> QuestFailed {
    QuestFailed { name: "rescue".into(), cause: PotionError("heal".into()) }
}

chain
    chain_messages(&failed()) == vec!["quest rescue failed", "potion heal is empty"]
    chain_messages(&PotionError("x".into())) == vec!["potion x is empty"]

anyhow_sees_the_chain
    let err = anyhow::Error::from(failed());
    format!("{err:#}") == "quest rescue failed: potion heal is empty"
    err.chain().count() == 2
```

## Hints

- `#[source]` goes above `pub cause: PotionError`.
- Start with `let mut current: Option<&dyn StdError> = Some(err);`
- In the loop: `messages.push(e.to_string()); current = e.source();`

## Solution

```diff src/lib.rs
 pub struct QuestFailed {
     pub name: String,
+    #[source]
@@
 pub fn chain_messages(err: &(dyn StdError + 'static)) -> Vec<String> {
-    todo!()
+    let mut messages = Vec::new();
+    let mut current: Option<&dyn StdError> = Some(err);
+    while let Some(e) = current {
+        messages.push(e.to_string());
+        current = e.source();
+    }
+    messages
```

## Quiz

Which field does `thiserror` take as the cause **without** any mark?

- [ ] a field called `cause`
- [x] a field called `source`
- [ ] the first field
- [ ] every field that is an error

`thiserror` looks at the name of the field. A field with another name needs `#[source]` or `#[from]`.
