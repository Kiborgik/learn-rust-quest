# 14 · The Error Forge

Cheat sheet for the two error crates that nearly every project uses.

| Crate | For | Gives you |
|---|---|---|
| `thiserror` | libraries | your own error types with less code |
| `anyhow` | programs | one type for every error, and you can add what you were doing |

## thiserror

```rust
use std::num::ParseIntError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum LoadError {
    #[error("the file is empty")]
    Empty,
    #[error("bad number: {0}")]
    BadNumber(#[from] ParseIntError),
    #[error("bad value for {key}")]
    BadValue { key: String, source: ParseIntError },
}
# fn main() { println!("{} {}", LoadError::Empty, LoadError::from("x".parse::<u32>().unwrap_err())); }
```

| You write | It does |
|---|---|
| `#[error("...")]` | the message, with the fields in it |
| `#[from]` | `?` can turn that error into yours, and it is kept as the cause |
| `#[source]`, or a field called `source` | only kept as the cause |

## anyhow

```rust
use anyhow::{Context, Result, bail, ensure};

fn read_level(text: &str) -> Result<u32> {
    ensure!(!text.is_empty(), "the save is empty");
    if text.starts_with('{') {
        bail!("JSON is not supported");
    }
    text.parse().with_context(|| format!("bad level: {text:?}"))
}
# fn main() { assert!(read_level("x").is_err()); assert_eq!(read_level("3").unwrap(), 3); }
```

| You print | You see |
|---|---|
| `{err}` | the outermost message |
| `{err:#}` | the whole chain in one line |
| `{err:?}` | the full report with "Caused by" |

`err.downcast_ref::<ParseIntError>()` gives you the original error.

## If you know another language

- `with_context` is Go's `fmt.Errorf("loading %s: %w", ...)`.
- The chain of causes is what Java prints as "Caused by".
- `anyhow::Error` is like `catch (Exception e)`, but you still see it in the signature.
