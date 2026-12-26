---
skill: RefCell | A `RefCell` checks the borrow rules while the program runs.
---
# The Hidden Mechanism

> A machine writes down every turn in a log. You can only look at the machine from outside. But the log still grows.

With a `&self` you can only read. But sometimes a value has to change anyway, for example a counter or a log. This is called **interior mutability**. There are two types for it.

`Cell` is for small values. It has `get`, `set` and `update`:

```rust
use std::cell::Cell;

let hits = Cell::new(0);
hits.set(5);
hits.update(|n| n + 1);
println!("{}", hits.get());
```

`RefCell` is for all other values. You borrow the value, and the rule is the same as always: many readers or one writer.

```rust
use std::cell::RefCell;

let log = RefCell::new(Vec::new());
log.borrow_mut().push("tick");
println!("{}", log.borrow().len());
```

The difference: a `RefCell` checks the rule **while the program runs**. If you break it, the program panics. So keep each borrow short.

## Task

1. Make `turns` a `Cell<u32>` and `log` a `RefCell<Vec<String>>`, and use them in `turn` and `history_len`.
2. `report` adds a line and returns the length of the log. It compiles, but it panics. Why?

## Checks

```checks
turning
    let c = Clockwork::new();
    let shared1 = &c;
    let shared2 = &c;
    shared1.turn("A");
    shared2.turn("B");
    c.turns.get() == 2
    c.history_len() == 2
    c.log.borrow()[1] == "turned by B"

reporting
    let c = Clockwork::new();
    c.turn("A");
    c.report() == 2
    c.log.borrow()[1] == "1 entries"
```

## Hints

- In `new`: `Cell::new(0)` and `RefCell::new(Vec::new())`.
- `self.turns.update(|n| n + 1);` and `self.log.borrow_mut().push(...)`
- In `report`, the reader `log` still exists when you want to write. Put `drop(log);` before it.

## Solution

```diff
 struct Clockwork {
-    turns: u32,
-    log: Vec<String>,
+    turns: Cell<u32>,
+    log: RefCell<Vec<String>>,
@@
     fn new() -> Self {
-        Clockwork { turns: 0, log: Vec::new() }
+        Clockwork { turns: Cell::new(0), log: RefCell::new(Vec::new()) }
@@
     fn turn(&self, by: &str) {
-        self.turns += 1;
-        self.log.push(format!("turned by {by}"));
+        self.turns.update(|n| n + 1);
+        self.log.borrow_mut().push(format!("turned by {by}"));
@@
     fn history_len(&self) -> usize {
-        self.log.len()
+        self.log.borrow().len()
@@
     fn report(&self) -> usize {
         let log = self.log.borrow();
         let summary = format!("{} entries", log.len());
+        drop(log);
```

## Quiz

What happens here?

```rust,should_panic
use std::cell::RefCell;

let c = RefCell::new(5);
let a = c.borrow_mut();
let b = c.borrow_mut();
# let _ = (&a, &b);
```

- [ ] it doesn't compile
- [x] it panics while running
- [ ] `b` waits until `a` is done
- [ ] nothing, that's fine

Two writers at the same time break the rule. With a `RefCell`, the compiler can't check this. So the program checks it while it runs, and panics.
