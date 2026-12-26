---
skill: Converting errors | With an `impl From`, `?` converts the error for you.
---
# From One Error to Another

> `?` can turn one kind of error into another. But first you have to show it how.

If the error has the wrong type, `?` converts it. For this you write an `impl From`:

```rust
use std::num::ParseIntError;

#[derive(Debug)]
enum LoadError {
    BadNumber(ParseIntError),
}

impl From<ParseIntError> for LoadError {
    fn from(e: ParseIntError) -> Self {
        LoadError::BadNumber(e)
    }
}

fn load(text: &str) -> Result<u32, LoadError> {
    let n = text.parse::<u32>()?;
    Ok(n)
}

println!("{:?}", load("x"));
```

There is also a shorter way. `Box<dyn std::error::Error>` means "any kind of error":

```rust
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let n: u32 = "42".parse()?;
    println!("{n}");
    Ok(())
}
```

A library should use its own error types, so that the caller can react. Small programs often use the `Box`.

## Task

1. `read_save` reads "SAVE:120". Teach `?` to turn a `ParseIntError` into a `SaveError`.
2. `total_gold` can fail in two ways. Let it return **any** error, so that a bad bonus keeps its own message.

## Checks

```checks
saves
    read_save("SAVE:120").unwrap() == 120
    read_save("120").unwrap_err().to_string() == "missing header"
    read_save("SAVE:abc").unwrap_err().to_string() == "corrupt save: invalid digit found in string"

gold
    total_gold("SAVE:100", "25").unwrap() == 125
    let error: Box<dyn Error> = total_gold("nope", "25").unwrap_err();
    error.to_string() == "missing header"
    total_gold("SAVE:100", "").unwrap_err().to_string() == "cannot parse integer from empty string"
```

## Hints

- `impl From<ParseIntError> for SaveError { fn from(e: ParseIntError) -> Self { SaveError::Corrupt(e) } }`
- Now it compiles, but a test still fails. The bonus is not part of the save, so its error isn't a `SaveError`.
- `fn total_gold(save: &str, bonus: &str) -> Result<u32, Box<dyn Error>>`

## Solution

```diff
 impl Error for SaveError {}

+impl From<ParseIntError> for SaveError {
+    fn from(e: ParseIntError) -> Self {
+        SaveError::Corrupt(e)
+    }
+}
+
@@
-fn total_gold(save: &str, bonus: &str) -> Result<u32, SaveError> {
+fn total_gold(save: &str, bonus: &str) -> Result<u32, Box<dyn Error>> {
```

## Quiz

`main` returns an `Err`. What happens?

- [ ] nothing, the error is lost
- [ ] the program panics
- [ ] it doesn't compile, `main` returns nothing
- [x] the error is printed, and the program ends with an exit code that means "failed"

It prints the `Debug` text of the error. Scripts and other programs can see the exit code.
