---
skill: Channels | A channel carries values from many threads to one receiver.
---
# Message Bees

> Each bee flies out and comes back with a message. The hive waits until all bees are back.

A **channel** sends values from one thread to another. There can be many senders, but only one receiver:

```rust
use std::sync::mpsc;
use std::thread;

let (sender, receiver) = mpsc::channel();
for i in 1..=3 {
    let sender = sender.clone();
    thread::spawn(move || sender.send(i * 10).unwrap());
}
drop(sender);
for value in receiver {
    println!("got {value}");
}
```

- Every thread gets its own `clone` of the sender.
- `send` moves the value to the other thread.
- The `for` loop ends when **all** senders are gone. If you forget to `drop` the first one, the loop waits forever.

## Task

`gather_nectar` sends one bee per flower. Each brings back 10 × the length of the flower's name. Return the sum.

First make it compile. Then make sure that it ends.

## Checks

```checks
nectar
    let flowers = vec![String::from("rose"), String::from("lily"), String::from("daisy")];
    gather_nectar(flowers) == 130
    gather_nectar(Vec::new()) == 0
```

## Hints

- Every bee needs its own sender: `let tx = tx.clone();` as the first line in the loop.
- If it never stops, one sender still exists: the first one.
- Write `drop(tx);` after the loop that starts the bees.

## Solution

```diff
 fn gather_nectar(flowers: Vec<String>) -> usize {
     let (tx, rx) = mpsc::channel();

     for flower in flowers {
+        let tx = tx.clone();
@@ fn gather_nectar
     }

+    drop(tx);
+
```

## Quiz

When does `for message in receiver` end?

- [ ] after the first message
- [ ] when the channel is empty
- [x] when the channel is empty and all senders are gone
- [ ] after a second of silence

An empty channel can get a new message at any time. When all senders are gone, no new message can come.
