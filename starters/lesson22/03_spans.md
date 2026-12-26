---
skill: Spans | A span gives its fields to every message inside of it.
crates: tracing tracing-subscriber
uses: capture.rs
---
# What Belongs Together

> The log says: "door broken". Which door? And which guard saw it? One line alone doesn't tell you enough.

A **span** is a part of your program with a name and fields. Every message inside of the span shows them, too:

```rust
use tracing::{info, info_span};

tracing_subscriber::fmt().without_time().init();
let span = info_span!("watch", guard = "Bo");
let _guard = span.enter();
info!("all quiet");
info!("door broken");
```

```text
INFO watch{guard="Bo"}: all quiet
INFO watch{guard="Bo"}: door broken
```

- The span ends when Rust drops `_guard`.
- A span can be inside of another span: `castle{...}:watch{...}: door broken`.
- Give the guard a name. With only `_`, Rust drops it at once, and the span ends.

## Task

All of `run_quest` should be in a span `quest` with the field `name`. Each step gets its own span `step` with the field `n`:

```text
quest{name=rescue}: started
quest{name=rescue}:step{n=1}: working
```

## Checks

```checks
use crate::capture::capture;

spans
    let log = capture(|| run_quest("rescue", 2));
    let lines: Vec<&str> = log.lines().collect();
    assert_eq!(lines.len(), 4, "{log}");
    assert!(lines[0].ends_with("quest{name=rescue}: started"), "{log}");
    assert!(lines[1].ends_with("quest{name=rescue}:step{n=1}: working"), "{log}");
    assert!(lines[2].ends_with("quest{name=rescue}:step{n=2}: working"), "{log}");
    assert!(lines[3].ends_with("quest{name=rescue}: finished"), "{log}");
```

## Hints

- `let quest = info_span!("quest", name = %name);` and `let _quest = quest.enter();`, at the top.
- The same inside of the loop, with `info_span!("step", n)`.

## Solution

```diff src/lib.rs
 pub fn run_quest(name: &str, steps: u32) {
+    let quest = info_span!("quest", name = %name);
+    let _quest = quest.enter();
     info!("started");
     for n in 1..=steps {
+        let step = info_span!("step", n);
+        let _step = step.enter();
```

## Quiz

Why is `let _ = span.enter();` wrong?

- [ ] `enter` has to be awaited
- [x] the guard is dropped at once, so the span ends at once
- [ ] a span can be entered only once
- [ ] it isn't wrong

`_` keeps nothing. `_guard` keeps the span open until the end of the block.
