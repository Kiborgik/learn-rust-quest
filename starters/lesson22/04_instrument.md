---
skill: instrument | `#[instrument]` makes a span for the whole function.
crates: tracing tracing-subscriber
uses: capture.rs
---
# The Secret Recipe

> The log should show every potion. But the recipe is secret, and it must never be in the log.

With one line above a function, you get a span for the whole function. It has the name of the function, and all arguments as fields:

```rust
use tracing::{info, instrument};

#[instrument]
fn open(door: &str, turns: u32) {
    info!("click");
}
# fn main() {
tracing_subscriber::fmt().without_time().init();
open("west", 2);
# }
```

The log shows `open{door="west" turns=2}: click`. There are options, too:

| Option | Does |
|---|---|
| `skip(key)` | leaves out an argument |
| `skip_all, fields(id)` | only what you list |
| `ret` | logs the result as well |
| `err` | logs the error, if there is one |

It also works on `async fn`.

**Never** write passwords, keys or private data into a log. Many people can read a log.

## Task

Put a span around `brew` that shows `potion` and `strength`, but not the secret recipe.

## Checks

```checks
use crate::capture::capture;

instrumented
    let log = capture(|| {
        assert_eq!(brew("tea", 3, "boil-steep-pour"), "tea x3 (15 steps)");
    });
    assert!(log.contains(r#"brew{potion="tea" strength=3}: bubbling"#), "{log}");
    assert!(!log.contains("boil"), "the secret leaked: {log}");
```

## Hints

- Write `#[instrument]` above `brew`. Then look at the message of the test.
- `#[instrument(skip(secret_recipe))]`

## Solution

```diff src/lib.rs
 pub mod capture;

 use tracing::{info, instrument};

+#[instrument(skip(secret_recipe))]
```

## Quiz

How does `#[instrument]` write the arguments?

- [ ] like `{}`
- [x] like `{:?}`
- [ ] it doesn't
- [ ] as JSON

So a text is in quotes. And every argument needs `Debug`, if you don't skip it.
