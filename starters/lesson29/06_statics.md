---
skill: Safe globals | Use an atomic or a `Mutex` instead of `static mut`.
ban: static mut, unsafe
---
# A Counter for All

> All guests write their name on the same wall at the same moment. In the morning, half of the names are missing.

A `static` is **one** value for the whole program. Everybody can change a `static mut`, and this is the problem: if two threads do it at the same time, you have a data race.

Since edition 2024, it is an error to borrow a `static mut`. You don't need it, because there are safe types for this:

```rust
use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{LazyLock, Mutex};

static VISITS: AtomicU32 = AtomicU32::new(0);
static GUESTS: Mutex<Vec<String>> = Mutex::new(Vec::new());
static PRICES: LazyLock<HashMap<&str, u32>> = LazyLock::new(|| HashMap::from([("bed", 5)]));
# fn main() {
let before = VISITS.fetch_add(1, Ordering::Relaxed);
GUESTS.lock().unwrap().push("Lumi".into());
println!("{before} {} {}", GUESTS.lock().unwrap().len(), PRICES["bed"]);
# }
```

- For numbers, use an **atomic**. `fetch_add` returns the **old** value.
- For all other types, use a `Mutex`.
- If the value has to be made by a function, use a `LazyLock`. It calls the function when you need the value for the first time.

`Relaxed` is fine for a simple counter.

## Task

Replace both `static mut` and remove all `unsafe`. The first `visit()` returns 1.

## Checks

```checks
use std::thread;

many_visitors_at_once
    let handles: Vec<_> = (0..8)
        .map(|_| {
            thread::spawn(|| {
                for _ in 0..1000 {
                    visit();
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    visit() == 8001

many_scribes
    thread::scope(|s| {
        for i in 0..4 {
            s.spawn(move || {
                for j in 0..100 {
                    log(&format!("scribe {i} line {j}"));
                }
            });
        }
    });
    log_len() == 400
```

## Hints

- `static VISITS: AtomicU32 = AtomicU32::new(0);` and `VISITS.fetch_add(1, Ordering::Relaxed) + 1`
- `static LOG: Mutex<Vec<String>> = Mutex::new(Vec::new());`
- `LOG.lock().unwrap().push(line.to_string());`

## Solution

```diff
-static mut VISITS: u32 = 0;
-static mut LOG: Vec<String> = Vec::new();
+use std::sync::Mutex;
+use std::sync::atomic::{AtomicU32, Ordering};

+static VISITS: AtomicU32 = AtomicU32::new(0);
+static LOG: Mutex<Vec<String>> = Mutex::new(Vec::new());
+
 pub fn visit() -> u32 {
-    unsafe {
-        VISITS += 1;
-        VISITS
-    }
+    VISITS.fetch_add(1, Ordering::Relaxed) + 1
@@
 pub fn log(line: &str) {
-    unsafe { LOG.push(line.to_string()) }
+    LOG.lock().unwrap().push(line.to_string());
@@
 pub fn log_len() -> usize {
-    unsafe { LOG.len() }
+    LOG.lock().unwrap().len()
```

## Quiz

What do you use instead of `static mut COUNTER: u32`?

- [ ] a variable in `main`
- [x] `static COUNTER: AtomicU32`
- [ ] `const COUNTER: u32`
- [ ] a `Box<u32>`

An atomic counts right, even with many threads, and you don't need `unsafe`. A `const` can never change.
