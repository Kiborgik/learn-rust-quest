---
skill: Filters | `RUST_LOG` chooses which messages you see.
crates: tracing tracing-subscriber
uses: capture.rs
---
# Turn Down the Noise

> The log is full of messages about bread. You look for messages about traps. A filter helps you.

A **filter** decides which messages you see. Most programs read it from the variable `RUST_LOG`:

| `RUST_LOG=` | You read |
|---|---|
| `warn` | warnings and errors |
| `info,my_app::db=debug` | info from all, every detail from one module |
| `off` | nothing |

```rust
use tracing::{debug, info};
use tracing_subscriber::EnvFilter;

mod dungeon {
    pub fn explore() {
        tracing::debug!("a trap!");
    }
}
# fn main() {
let filter = EnvFilter::new(concat!("warn,", module_path!(), "::dungeon=debug"));
tracing_subscriber::fmt().with_env_filter(filter).init();
info!("bread is cheap today");
dungeon::explore();
# }
```

You see only the message about the trap. In a real program you write `EnvFilter::from_default_env()`. Then you can change the filter without a new build.

## Task

`logger` shows all messages. It should use the filter in `directives`.

## Checks

```checks
fn run(directives: &str) -> String {
    let buf = Buf::default();
    tracing::subscriber::with_default(logger(buf.clone(), directives), || {
        town::visit();
        dungeon::explore();
    });
    buf.text()
}

only_warnings
    let log = run("warn");
    assert_eq!(log.lines().count(), 1, "{log}");
    log.contains("the bridge is out")

debug_one_module
    let log = run("warn,l22_05_filter::dungeon=debug");
    assert!(log.contains("checking for traps"), "{log}");
    assert!(log.contains("explored"), "{log}");
    assert!(!log.contains("buying bread"), "{log}");
    assert_eq!(log.lines().count(), 3, "{log}");

off
    run("off") == ""
```

## Hints

- One line allows all messages: `.with_max_level(...)`. Remove it.
- `.with_env_filter(EnvFilter::new(directives))`, with `use tracing_subscriber::EnvFilter;`

## Solution

```diff src/lib.rs
 pub mod capture;

 use capture::Buf;
+use tracing_subscriber::EnvFilter;
@@
 pub fn logger(buf: Buf, directives: &str) -> impl tracing::Subscriber + Send + Sync {
     tracing_subscriber::fmt()
         .with_writer(buf)
         .with_ansi(false)
         .without_time()
         .with_target(false)
-        .with_max_level(tracing::Level::TRACE)
+        .with_env_filter(EnvFilter::new(directives))
```

## Quiz

What does `RUST_LOG=info,my_app::db=debug` mean?

- [ ] every detail from everywhere
- [x] info from everywhere, and every detail from the module `db`
- [ ] only the module `db`
- [ ] info only from the module `db`

So you see many details from the part where you look for a bug, and only the important messages from all other parts.
