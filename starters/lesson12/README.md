# 12 · The Hive of Threads

Cheat sheet for threads, channels, locks and counters.

| You want | Use |
|---|---|
| work in the background, one result | `thread::spawn` and `join` |
| several threads on your own data | `thread::scope` |
| to send values from thread to thread | `mpsc::channel` |
| one value that many threads change | `Arc<Mutex<T>>` |
| many readers, few writers | `Arc<RwLock<T>>` |
| a counter or a flag | `AtomicU32`, `AtomicBool` |

```rust
use std::sync::{Arc, Mutex};
use std::thread;

let honey = Arc::new(Mutex::new(0));
let mut bees = Vec::new();
for _ in 0..4 {
    let honey = Arc::clone(&honey);
    bees.push(thread::spawn(move || {
        *honey.lock().unwrap() += 1;
    }));
}
for bee in bees {
    bee.join().unwrap();
}
println!("{}", honey.lock().unwrap());
```

```rust
use std::sync::mpsc;
use std::thread;

let (sender, receiver) = mpsc::channel();
for i in 0..3 {
    let sender = sender.clone();
    thread::spawn(move || sender.send(i).unwrap());
}
drop(sender);
println!("{}", receiver.iter().sum::<i32>());
```

Without `drop(sender)`, the receiver waits forever.

## Send and Sync

| Trait | Means | Not for |
|---|---|---|
| `Send` | may move to another thread | `Rc` |
| `Sync` | may be shared with another thread | `Cell`, `RefCell`, `Rc` |

The compiler checks both. A data race is a compile error.

It does **not** protect you from:

- **Deadlocks**: two threads wait for each other's lock. Hold one lock at a time.
- **Old values**: you read a value, unlock it, and use it. But another thread may have changed it. Do both steps under one lock. For an atomic, use `try_update`.
- **Long locks**: if you lock in a `match` or `while let` line, the lock stays until the end of the body.

## If you know another language

- In Java you can forget to lock. In Rust the data is inside the `Mutex`, so you have to lock it first.
- Channels work like in Go. The loop over a receiver ends when all senders are gone.
- There is no global lock as in Python. Four threads really use four cores.
