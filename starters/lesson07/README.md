# 7 · The Fortress of Failure

Cheat sheet for `panic!`, `Result`, `?` and your own error types.

| What went wrong | Use |
|---|---|
| a bug, something that can never happen | `panic!`, `expect` |
| something normal: bad input, a missing file | `Result` |

A function that never returns has the type `!`: `fn give_up(why: &str) -> !`. You can call it in a place where Rust needs a value of any type.

```rust
use std::num::ParseIntError;

fn add(a: &str, b: &str) -> Result<u32, ParseIntError> {
    let a: u32 = a.parse()?;
    let b: u32 = b.parse()?;
    Ok(a + b)
}
# fn main() { assert_eq!(add("1", "2"), Ok(3)); assert!(add("1", "x").is_err()); }
```

`?` takes the value out of an `Ok`, or leaves the function with the `Err`. It works on `Option` too, in a function that returns an `Option`.

## Helpers instead of match

| Method | Does |
|---|---|
| `map(f)` | changes the value inside |
| `map_err(f)` | changes the error |
| `and_then(f)` | next step, which may fail as well |
| `ok_or(e)` | `Option` to `Result` |
| `(n > 0).ok_or(e)` | `bool` to `Result` |
| `ok()` | `Result` to `Option` |
| `unwrap_or(x)`, `unwrap_or_default()` | the value, or a default |
| `map_or(x, f)`, `map_or_default(f)` | `map` and a default in one step |
| `is_some_and(f)`, `is_ok_and(f)` | is there a value, and does it fit? |
| `is_none_or(f)` | is there none, or does it fit? |
| `flatten()` | `Some(Some(x))` becomes `Some(x)` |

## Your own error type

```rust
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
enum LoadError {
    Empty,
    BadNumber(ParseIntError),
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            LoadError::Empty => write!(f, "the file is empty"),
            LoadError::BadNumber(e) => write!(f, "bad number: {e}"),
        }
    }
}

impl std::error::Error for LoadError {}

impl From<ParseIntError> for LoadError {
    fn from(e: ParseIntError) -> Self {
        LoadError::BadNumber(e)
    }
}
# fn main() { let e: LoadError = "x".parse::<u32>().unwrap_err().into(); println!("{e} {}", LoadError::Empty); }
```

With this `From`, `?` turns a `ParseIntError` into a `LoadError`. In small programs, `Box<dyn std::error::Error>` takes any error.

## If you know another language

| There | In Rust |
|---|---|
| `throw`, `try`, `catch` | `return Err(...)`, `?`, `match` |
| Go: `if err != nil { return err }` | `?` |
| `NullPointerException` | `Option`, or a visible `unwrap()` |

Search a project for `unwrap()` and you see every place where it could crash.
