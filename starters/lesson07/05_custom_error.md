---
skill: Your own errors | An error enum tells the caller which error it is.
uses: costs.rs
---
# Give It a Name

> Your spell doesn't work, and the wizard doesn't tell you **why**. Give every error a name and a message.

A `String` is a simple error. But for the caller, all errors look the same. With an `enum`, the caller sees which error it is:

```rust
use std::fmt;

#[derive(Debug, PartialEq)]
enum DoorError {
    Locked,
    TooHeavy { weight: u32 },
}

impl fmt::Display for DoorError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            DoorError::Locked => write!(f, "the door is locked"),
            DoorError::TooHeavy { weight } => write!(f, "too heavy, {weight} kg"),
        }
    }
}

impl std::error::Error for DoorError {}

println!("{} / {}", DoorError::Locked, DoorError::TooHeavy { weight: 90 });
```

- `Display` is the text for people. It makes `{}` and `.to_string()` work.
- `write!` is `format!`, but it writes into `f`.
- `impl std::error::Error` says that this type is an error. It needs no code of its own.

For now, copy this code and change it. Region 8 explains `impl ... for`.

The costs of all spells are in the file `costs.rs`. `mod costs;` loads it, and `costs::cost_of("heal")` gives `Some(10)`.

## Task

1. Write `Display` for `CastError`: "need 30 mana, have 12", "unknown spell: zap", "you are silenced".
2. Mark it as an error with `impl std::error::Error`.
3. `cast` doesn't check the mana. If you have too little, return `NotEnoughMana`.

## Checks

```checks
casting
    cast("heal", 50, false) == Ok(40)
    cast("heal", 50, true) == Err(CastError::Silenced)
    cast("fireball", 12, false) == Err(CastError::NotEnoughMana { needed: 30, have: 12 })
    cast("teleport", 99, false) == Err(CastError::UnknownSpell(String::from("teleport")))

messages
    let e = CastError::NotEnoughMana { needed: 30, have: 12 };
    e.to_string() == "need 30 mana, have 12"
    CastError::UnknownSpell("zap".into()).to_string() == "unknown spell: zap"
    CastError::Silenced.to_string() == "you are silenced"

is_a_real_error
    let boxed: Box<dyn std::error::Error> = Box::new(CastError::Silenced);
    boxed.to_string() == "you are silenced"
```

## Hints

- Copy the example and change the arms of the `match`.
- `CastError::NotEnoughMana { needed, have } => write!(f, "need {needed} mana, have {have}"),`
- In `cast`: `if mana < cost { return Err(CastError::NotEnoughMana { needed: cost, have: mana }); }`

## Solution

```diff
 enum CastError {
     NotEnoughMana { needed: u32, have: u32 },
     UnknownSpell(String),
     Silenced,
 }

+impl fmt::Display for CastError {
+    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
+        match self {
+            CastError::NotEnoughMana { needed, have } => write!(f, "need {needed} mana, have {have}"),
+            CastError::UnknownSpell(name) => write!(f, "unknown spell: {name}"),
+            CastError::Silenced => write!(f, "you are silenced"),
+        }
+    }
+}
+
+impl std::error::Error for CastError {}
+
@@ fn cast
     };
+    if mana < cost {
+        return Err(CastError::NotEnoughMana { needed: cost, have: mana });
+    }
```

## Quiz

Your type implements `Display`. What do you get for free?

- [ ] `==`
- [x] `.to_string()`
- [ ] `{:?}`
- [ ] `.clone()`

Everything that works with `{}` also has `.to_string()`. The `{:?}` comes from `Debug`.
