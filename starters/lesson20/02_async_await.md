---
skill: async and await | An `async fn` does nothing until you `.await` it.
uses: clockwork.rs
---
# async and await

> You don't want to write `poll` by hand every time. With two words, the compiler does it for you.

An `async fn` returns a future. The compiler writes the `poll` for it:

```rust
use std::pin::pin;
use std::task::{Context, Waker};

async fn dig(depth: u32) -> u32 {
    println!("digging {depth}");
    depth * 10
}

async fn trip() -> u32 {
    let rest = async { 5 };
    dig(1).await + rest.await
}

let trip = trip();
println!("nothing happened yet");
let mut cx = Context::from_waker(Waker::noop());
println!("{:?}", pin!(trip).poll(&mut cx));
```

```output
nothing happened yet
digging 1
Ready(15)
```

- If you call an `async fn`, it runs **nothing**. You only get a future.
- `.await` waits for it and gives you the value. It only works inside of `async`.
- `async { ... }` makes a future without a function. `async move { ... }` owns the variables that it uses, like a closure.

If you forget the `.await`, you have a future and not the number. Then the compiler says that it can't add a future to a `u32`.

## Task

1. In `expedition`, one `.await` is missing.
2. `total_depth` digs at every depth, one after the other, and returns the sum.
3. `later` returns a future that gives `x + 1`.

## Checks

```checks
expeditions
    block_on(expedition()) == 30
    block_on(total_depth(&[1, 2, 3])) == 60
    block_on(later(41)) == 42
```

## Hints

- `dig(1)` is still a future there.
- `let mut total = 0; for depth in depths { total += dig(*depth).await; } total`
- `async move { x + 1 }`

## Solution

```diff
 async fn expedition() -> u32 {
-    let first = dig(1);
+    let first = dig(1).await;
@@
 async fn total_depth(depths: &[u32]) -> u32 {
-    todo!()
+    let mut total = 0;
+    for depth in depths {
+        total += dig(*depth).await;
+    }
+    total
@@
 fn later(x: u32) -> impl Future<Output = u32> {
-    todo!()
+    async move { x + 1 }
```

## Quiz

What does `dig(1)` do if you don't `.await` it?

- [ ] it digs on a new thread
- [ ] it digs, and the program waits
- [x] nothing, it only makes a future
- [ ] it digs in the background

In Rust, a future is lazy. It does nothing until you `.await` it. In JavaScript, the work starts at once.
