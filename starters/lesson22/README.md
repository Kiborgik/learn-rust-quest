# 22 · The Watchtower

Cheat sheet for logs with `tracing`.

```rust
use tracing::{info, info_span, instrument, warn};
use tracing_subscriber::EnvFilter;

#[instrument(skip(password))]
fn login(name: &str, password: &str) {
    info!("welcome");
}
# fn main() {
let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
tracing_subscriber::fmt().with_env_filter(filter).init();
warn!(hp = 7, "low health");
info_span!("quest", id = 42).in_scope(|| info!("started"));
login("Ferris", "crab123");
# }
```

| You write | You get |
|---|---|
| `trace!` `debug!` | details for developers |
| `info!` | normal, but good to know |
| `warn!` | something is strange, but the program goes on |
| `error!` | something failed |
| `hp` | the value |
| `%name` | the value as with `{}` |
| `?items` | the value as with `{:?}` |

## Spans

A **span** is a part of your program with a name. Every event in it shows this name, too.

- Normal code: `let _guard = span.enter();`. Never write only `_`.
- Whole functions: `#[instrument]`
- Async: `future.instrument(span)` or `#[instrument]`. Never `enter()` across an `.await`.

## What do you want to see?

| `RUST_LOG=` | You see |
|---|---|
| `warn` | warnings and errors |
| `info,my_app::db=debug` | info, and everything about one module |
| `off` | nothing |

Never log passwords, tokens or private data. Use `skip` for them.

## If you know another language

Events and levels work like in log4j or Python's `logging`. Spans are new: with them, every line shows where it comes from.
