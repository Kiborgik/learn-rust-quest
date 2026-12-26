---
skill: Arc | An `Arc` lets several threads own the same value.
must: spawn
---
# Shared Honey

> Many bees fill the same jar, so the jar needs many owners. But `Rc` doesn't work with threads.

Several threads should **own** the same `Mutex`. An `Rc` can't do that, because its counter isn't safe with several threads. So this doesn't compile:

```rust,compile_fail
use std::rc::Rc;
use std::sync::Mutex;
use std::thread;

let jar = Rc::new(Mutex::new(0));
thread::spawn(move || *jar.lock().unwrap() += 1);
```

`Arc` is the `Rc` for threads:

```rust
use std::sync::{Arc, Mutex};
use std::thread;

let jar = Arc::new(Mutex::new(0));
let mut bees = Vec::new();
for _ in 0..10 {
    let jar = Arc::clone(&jar);
    bees.push(thread::spawn(move || *jar.lock().unwrap() += 1));
}
for bee in bees {
    bee.join().unwrap();
}
println!("{}", jar.lock().unwrap());
```

How does Rust know this? There are two traits. A type with `Send` can move to another thread. A type with `Sync` can be shared by several threads. `Rc` has none of them.

## Task

1. `count_with_bees` uses an `Rc`. That is the wrong type here.
2. In `collect_names`, every bee pushes its name into one shared list: "bee 0", "bee 1" and so on. Return the list sorted, because threads finish in any order.

## Checks

```checks
counting
    count_with_bees(8, 1000) == 8000
    count_with_bees(1, 5) == 5

names
    collect_names(3) == vec!["bee 0", "bee 1", "bee 2"]
```

## Hints

- Replace `Rc` with `Arc`, everywhere.
- `let names = Arc::new(Mutex::new(Vec::new()));` and in the thread `names.lock().unwrap().push(format!("bee {i}"));`
- After all joins: `let mut names = names.lock().unwrap().clone(); names.sort(); names`

## Solution

```diff
-use std::rc::Rc;
@@
 fn count_with_bees(bees: u32, trips: u32) -> u32 {
-    let honey = Rc::new(Mutex::new(0));
+    let honey = Arc::new(Mutex::new(0));
     let mut handles = Vec::new();
     for _ in 0..bees {
-        let honey = Rc::clone(&honey);
+        let honey = Arc::clone(&honey);
@@
 fn collect_names(bees: u32) -> Vec<String> {
-    todo!()
+    let names = Arc::new(Mutex::new(Vec::new()));
+    let mut handles = Vec::new();
+    for i in 0..bees {
+        let names = Arc::clone(&names);
+        handles.push(thread::spawn(move || names.lock().unwrap().push(format!("bee {i}"))));
+    }
+    for h in handles {
+        h.join().unwrap();
+    }
+    let mut names = names.lock().unwrap().clone();
+    names.sort();
+    names
```

## Quiz

Which of these can't move to another thread?

- [ ] `Arc<Mutex<i32>>`
- [ ] `String`
- [x] `Rc<i32>`
- [ ] `Vec<u8>`

If two threads change the counter of an `Rc` at the same time, the number can be wrong. Then Rust would free the value too early, or never.
