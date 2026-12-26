---
skill: Log levels | A level says how important a message is.
crates: tracing tracing-subscriber
uses: capture.rs
---
# The Watchtower Log

> The guard of the watchtower shouted everything that he saw. Now he writes it into a book. For each entry he also writes how important it is.

In a log, every message has a **level**. Later you can choose which levels you want to read. A good crate for this is `tracing`:

```rust
use tracing::{error, info, warn};

tracing_subscriber::fmt().without_time().init();
info!("gate opened");
warn!("the rope is thin");
error!("the rope is gone");
```

| Level | For |
|---|---|
| `trace!` `debug!` | details for the developer |
| `info!` | normal things that are good to know |
| `warn!` | something is strange, but the program goes on |
| `error!` | something failed |

The macros only **make** the messages. A **subscriber** writes them. You set it once in `main`, here with `tracing_subscriber::fmt()`. Without a subscriber, nothing is written, and the macros cost almost no time.

In the tests, a small helper in `capture.rs` collects the messages.

## Task

`open_chest` uses `println!`. Use the log instead: an empty chest is a warning, a mimic is an error, the rest is info. The texts and results stay the same.

## Checks

```checks
use crate::capture::capture;

levels
    let log = capture(|| {
        assert_eq!(open_chest(50), 50);
        assert_eq!(open_chest(0), 0);
        assert_eq!(open_chest(5000), 0);
    });
    let lines: Vec<&str> = log.lines().collect();
    assert_eq!(lines.len(), 3, "{log}");
    assert!(lines[0].contains("INFO") && lines[0].contains("chest opened"), "{log}");
    assert!(lines[1].contains("WARN") && lines[1].contains("the chest was empty"), "{log}");
    assert!(lines[2].contains("ERROR") && lines[2].contains("it was a mimic!"), "{log}");
```

## Hints

- `use tracing::{error, info, warn};`
- Replace each `println!` with the right macro.

## Solution

```diff src/lib.rs
 pub mod capture;

+use tracing::{error, info, warn};
+
 pub fn open_chest(gold: u32) -> u32 {
     if gold == 0 {
-        println!("the chest was empty");
+        warn!("the chest was empty");
         0
     } else if gold > 1000 {
-        println!("it was a mimic!");
+        error!("it was a mimic!");
         0
     } else {
-        println!("chest opened");
+        info!("chest opened");
```

## Quiz

There is no subscriber. What happens to an `info!`?

- [ ] it is printed on the screen
- [x] nothing is written, and it costs almost no time
- [ ] the program panics
- [ ] it is stored until there is a subscriber

The program decides what it wants to see. So a library can use the log without a problem.
