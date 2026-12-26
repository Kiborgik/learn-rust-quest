---
skill: Async channels | A full channel lets a fast sender wait.
crates: tokio
must: spawn, oneshot
---
# Carrier Pigeons

> Pigeons bring reports to the guild. If you have a question, one pigeon brings you one answer.

These channels work like the ones in region 12, but you wait with `.await`:

```rust
use tokio::sync::{mpsc, oneshot};

# #[tokio::main]
# async fn main() {
let (tx, mut rx) = mpsc::channel(8);
tokio::spawn(async move {
    for n in 1..=3 {
        tx.send(n).await.unwrap();
    }
});
while let Some(n) = rx.recv().await {
    println!("report {n}");
}

let (answer, question) = oneshot::channel();
tokio::spawn(async move { answer.send("under the mat").unwrap() });
println!("{}", question.await.unwrap());
# }
```

- This `mpsc` channel has **room for 8** values. If it is full, `send` waits. So a fast sender can't fill up the memory.
- The loop ends when all senders are gone.
- `oneshot` sends exactly one value. Use it for an answer.

## Task

1. `gather`: `n` pigeons, each one a task. Pigeon `i` brings `i * 10`, starting with 1. Return the sum.
2. `ask_keeper`: a task counts the bytes of the question, `question.len()`, and sends the answer back with a `oneshot`.

## Checks

```checks
#[tokio::test]
pigeons
    gather(4).await == 100
    gather(0).await == 0
    gather(100).await == 50_500

#[tokio::test]
keeper
    ask_keeper("where is the key?".into()).await == 17
```

## Hints

- In the loop: `let tx = tx.clone(); tokio::spawn(async move { tx.send(i * 10).await.unwrap(); });`
- Then write `drop(tx);`. Without it, the `while let` waits forever for your own sender.
- `let (tx, rx) = oneshot::channel(); tokio::spawn(async move { let _ = tx.send(question.len()); }); rx.await.unwrap()`

## Solution

```diff src/lib.rs
 pub async fn gather(n: u32) -> u32 {
-    todo!()
+    let (tx, mut rx) = mpsc::channel(8);
+    for i in 1..=n {
+        let tx = tx.clone();
+        tokio::spawn(async move { tx.send(i * 10).await.unwrap() });
+    }
+    drop(tx);
+    let mut total = 0;
+    while let Some(report) = rx.recv().await {
+        total += report;
+    }
+    total
@@
 pub async fn ask_keeper(question: String) -> usize {
-    todo!()
+    let (tx, rx) = oneshot::channel();
+    tokio::spawn(async move {
+        let _ = tx.send(question.len());
+    });
+    rx.await.unwrap()
```

## Quiz

Why does `mpsc::channel(8)` have a limit?

- [ ] it's faster
- [x] a sender that is too fast has to wait, and the memory doesn't fill up
- [ ] more than 8 senders aren't possible
- [ ] a channel without a limit doesn't exist

This is called **backpressure**. Without it, a fast sender and a slow receiver need more and more memory.
