---
skill: Pin | `Pin` promises that a future doesn't move in memory.
uses: clockwork.rs
---
# Pinned in Place

> You put a map on the wall and write notes next to it. If the map moves, your notes are in the wrong place. So you pin it.

An `async` future can have a variable in it **and** a reference to this variable. If the future moves in memory, the reference points to the old place.

So after the first `poll`, the future has to stay at its place. `Pin` is a promise: this value doesn't move anymore.

There are two ways to pin a future:

```rust
use std::pin::{Pin, pin};

let on_the_stack = pin!(async { 1 });

type Job = Pin<Box<dyn Future<Output = u32>>>;
let on_the_heap: Vec<Job> = vec![Box::pin(async { 1 }), Box::pin(async { 2 })];
println!("{} jobs wait", on_the_heap.len());
```

You will see the second one very often. Every `async` block has its own type, and this type has no name. If you want different futures in one list, you need a `Box`. And you can only await such a boxed future if it is pinned.

Normal types like numbers or `String` can always move. For them, `Pin` changes nothing.

## Task

`quests` makes a list of different futures, and `run_all` awaits them one by one. But the boxes aren't pinned. Fix this.

## Checks

```checks
all_quests
    block_on(run_all(quests())) == 45
    block_on(run_all(Vec::new())) == 0
```

## Hints

- "cannot be unpinned" means that the future has to be pinned, but it isn't.
- The type in both functions: `Vec<Pin<Box<dyn Future<Output = u32>>>>`, with `use std::pin::Pin;`
- `Box::pin(dig(1))` instead of `Box::new(dig(1))`

## Solution

```diff
 mod clockwork;

 use clockwork::block_on;
+use std::pin::Pin;
@@
 async fn dig(depth: u32) -> u32 {
     depth * 10
 }

-fn quests() -> Vec<Box<dyn Future<Output = u32>>> {
-    vec![Box::new(dig(1)), Box::new(async { 5 }), Box::new(dig(3))]
+fn quests() -> Vec<Pin<Box<dyn Future<Output = u32>>>> {
+    vec![Box::pin(dig(1)), Box::pin(async { 5 }), Box::pin(dig(3))]
 }

-async fn run_all(quests: Vec<Box<dyn Future<Output = u32>>>) -> u32 {
+async fn run_all(quests: Vec<Pin<Box<dyn Future<Output = u32>>>>) -> u32 {
```

## Quiz

Why do some futures have to be pinned?

- [ ] it makes them faster
- [x] they can hold references into themselves, and a move would break those
- [ ] it makes them safe for threads
- [ ] the operating system wants it

In async code you can write `use(&x).await`. Then the future has `x` in it, and also a reference to `x`.
