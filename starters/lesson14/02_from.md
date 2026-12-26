---
skill: From in one word | `#[from]` lets `?` convert the error and keeps its cause.
crates: thiserror
---
# The Automatic Conversion

> There is a wrong number in the save file. The player should read "bad level", and not only "invalid digit".

In region 7 you wrote an `impl From`, so that `?` could turn one error into another. Here it is one word: `#[from]`.

```rust
use std::num::ParseIntError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum LoadError {
    #[error("the file is empty")]
    Empty,
    #[error("bad number: {0}")]
    BadNumber(#[from] ParseIntError),
}

fn load(text: &str) -> Result<u32, LoadError> {
    if text.is_empty() {
        return Err(LoadError::Empty);
    }
    Ok(text.parse()?)
}

println!("{}", load("x").unwrap_err());
```

`#[from]` also stores the first error as the **cause**. `err.source()` returns it.

## Task

`load_level` uses `?` with a parse error. Change the `enum`, so that this works. Don't change the function.

## Checks

```checks
use std::error::Error;

loading
    load_level(" 12 ").unwrap() == 12
    matches!(load_level("  "), Err(SaveError::Empty))

bad_numbers
    let err = load_level("twelve").unwrap_err();
    matches!(err, SaveError::BadLevel(_))
    err.to_string() == "bad level: invalid digit found in string"

the_error_converts_by_itself
    let error: SaveError = "x".parse::<u32>().unwrap_err().into();
    matches!(error, SaveError::BadLevel(_))

source_is_recorded
    let err = load_level("x").unwrap_err();
    let cause = err.source().expect("BadLevel should have a source");
    cause.to_string() == "invalid digit found in string"
    SaveError::Empty.source().is_none()
```

## Hints

- "`?` couldn't convert the error": there is no `From` yet.
- `BadLevel(#[from] ParseIntError)`

## Solution

```diff src/lib.rs
 pub enum SaveError {
     #[error("save file is empty")]
     Empty,
     #[error("bad level: {0}")]
-    BadLevel(ParseIntError),
+    BadLevel(#[from] ParseIntError),
```

## Quiz

Which one lets `?` turn a `ParseIntError` into your variant?

- [ ] `#[source]`
- [ ] `#[error]`
- [x] `#[from]`
- [ ] `#[convert]`

`#[from]` writes the `impl From`. `#[source]` only stores the cause. It converts nothing.
