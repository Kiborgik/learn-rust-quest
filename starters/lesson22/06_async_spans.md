---
skill: Spans in async code | Put the span on the future, not on the thread.
crates: tokio tracing tracing-subscriber
uses: capture.rs
---
# Spans and async

> Two couriers are on the road at the same time. In the log, their messages are mixed up.

`span.enter()` works for the **thread**. At an `.await`, your task pauses, and another task runs on the same thread. Its messages are then in your span.

So put the span on the **future**. Then it is only active while this future runs:

```rust
use tracing::{Instrument, info, info_span, instrument};

async fn cook(id: u32) {
    async {
        info!("chopping");
        tokio::task::yield_now().await;
        info!("done");
    }
    .instrument(info_span!("cook", id))
    .await;
}

#[instrument]
async fn bake(id: u32) {
    info!("kneading");
}
# #[tokio::main]
# async fn main() {
tracing_subscriber::fmt().without_time().init();
tokio::join!(cook(1), cook(2), bake(3));
# }
```

`#[instrument]` on an `async fn` does this for you.

## Task

Two couriers are on the road at the same time. Fix `deliver`, so that every line shows the right courier.

## Checks

```checks
use crate::capture::capture;

untangled
    let log = capture(|| {
        let rt = tokio::runtime::Builder::new_current_thread().build().unwrap();
        rt.block_on(async {
            tokio::join!(deliver(1), deliver(2));
        });
    });
    let lines: Vec<&str> = log.lines().collect();
    assert_eq!(lines.len(), 4, "{log}");
    for line in lines {
        let id = line.chars().rev().find(|c| c.is_ascii_digit()).unwrap();
        assert!(line.contains(&format!("courier{{id={id}}}: ")), "wrong span: {line}");
        assert_eq!(line.matches("courier{").count(), 1, "tangled spans: {line}");
    }
```

## Hints

- The bug is `span.enter()` together with `.await`.
- `async move { ... }.instrument(info_span!("courier", id)).await`, with everything else inside of the block.
- Shorter: write `#[tracing::instrument(name = "courier")]` above the function, and remove the other span.

## Solution

```diff src/lib.rs
 pub async fn deliver(id: u32) {
-    let span = info_span!("courier", id);
-    let _guard = span.enter();
-    info!("picked up parcel {id}");
-    yield_now().await;
-    info!("delivered parcel {id}");
+    let trip = async move {
+        info!("picked up parcel {id}");
+        yield_now().await;
+        info!("delivered parcel {id}");
+    };
+    trip.instrument(info_span!("courier", id)).await
```

## Quiz

How do you put a span around a future?

- [ ] `span.enter()` before the `.await`
- [x] `future.instrument(span)` or `#[instrument]`
- [ ] give it its own thread
- [ ] spans don't work with async

The span starts when the runtime polls the future. It ends when the future returns `Pending`.
