---
skill: Result | A `Result` says that a function can fail, and why.
---
# Two Paths

> The guard at the gate has two answers: "welcome", or "no" with a reason.

A function that can fail returns a `Result`: `Ok(value)` or `Err(reason)`.

```rust
fn divide(a: u32, b: u32) -> Result<u32, String> {
    if b == 0 {
        return Err(String::from("can't divide by zero"));
    }
    Ok(a / b)
}

match divide(10, 0) {
    Ok(n) => println!("{n}"),
    Err(reason) => println!("Oops: {reason}"),
}
```

The number is inside of the `Ok`. You have to check the `Result` before you can use it.

`parse` returns a `Result` too, because text is not always a number:

```rust
let good = "42".parse::<u32>();
let bad = "abc".parse::<u32>();
println!("{good:?} {}", bad.is_err());
```

## Task

1. `buy_potion` has to return an `Ok` or an `Err`.
2. `parse_level` reads a level. Other text gives "not a number". A 0 gives "level must be at least 1".

## Checks

```checks
buying
    buy_potion(30, 25) == Ok(5)
    buy_potion(10, 25) == Err(String::from("need 15 more gold"))

levels
    parse_level("12") == Ok(12)
    parse_level("twelve") == Err(String::from("not a number"))
    parse_level("0") == Err(String::from("level must be at least 1"))
```

## Hints

- The good case needs an `Ok`: `Ok(gold - price)`
- An `if` without `else` can't be the result. Write `return Err(...);` or add an `else`.
- `match text.parse::<u32>() { Ok(0) => Err("level must be at least 1".to_string()), Ok(n) => Ok(n), Err(_) => Err("not a number".to_string()) }`

## Solution

```diff
 fn buy_potion(gold: u32, price: u32) -> Result<u32, String> {
     if gold < price {
-        Err(format!("need {} more gold", price - gold))
+        return Err(format!("need {} more gold", price - gold));
     }
-    gold - price
+    Ok(gold - price)
@@
 fn parse_level(text: &str) -> Result<u32, String> {
-    todo!()
+    match text.parse::<u32>() {
+        Ok(0) => Err("level must be at least 1".to_string()),
+        Ok(n) => Ok(n),
+        Err(_) => Err("not a number".to_string()),
+    }
```

## Quiz

What does `fn load(path: &str) -> Result<Save, LoadError>` tell you that a function with exceptions doesn't?

- [ ] how long loading takes
- [ ] that it never fails
- [x] that it can fail, and with what
- [ ] where the file is

You see the possible error in the type. You don't have to read the docs or the code.
