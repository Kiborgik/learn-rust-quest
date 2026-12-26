---
skill: Executors | `wake` puts a task into the queue, and the loop polls it.
uses: clockwork.rs
---
# Build a Runtime

> Now you write the part that runs many futures. `tokio` does the same, only bigger.

An **executor** runs many tasks. It has a queue:

```text
queue:  [a] [b] [c]     take out a and poll it once
        [b] [c]         a is Pending, so it waits
        [b] [c] [a]     something wakes a: it goes back into the queue
```

- A **task** has a boxed future and a sender for the queue.
- To **wake** a task means to put it back into the queue.
- The loop takes out one task and polls it **once**.

If your type has the trait `Wake`, you can make a `Waker` from it:

```rust
use std::sync::Arc;
use std::task::{Wake, Waker};

struct Bell(&'static str);

impl Wake for Bell {
    fn wake(self: Arc<Self>) {
        println!("{}!", self.0);
    }
}

let waker = Waker::from(Arc::new(Bell("ding")));
waker.wake();
```

`tokio` and other runtimes work like this, too. They also have timers and the network, and these call the wakers at the right moment.

## Task

1. `wake` puts the task back into the queue.
2. `run` works until the queue is empty. If a task isn't ready, put its future back into its slot. If it is ready, the slot stays empty.

## Checks

```checks
interleaves_tasks
    let log = Arc::new(Mutex::new(Vec::new()));
    let ex = Executor::new();
    for name in ["a", "b", "c"] {
        let log = log.clone();
        ex.spawn(async move {
            for i in 1..=2 {
                log.lock().unwrap().push(format!("{name}{i}"));
                yield_now().await;
            }
        });
    }
    ex.run();
    *log.lock().unwrap() == vec!["a1", "b1", "c1", "a2", "b2", "c2"]

many_tasks_finish
    let done = Arc::new(Mutex::new(0));
    let ex = Executor::new();
    for _ in 0..100 {
        let done = done.clone();
        ex.spawn(async move {
            yield_now().await;
            *done.lock().unwrap() += 1;
        });
    }
    ex.run();
    *done.lock().unwrap() == 100
```

## Hints

- `let _ = self.queue.send(self.clone());`
- `while let Ok(task) = self.ready.try_recv() { let mut slot = task.future.lock().unwrap(); ... }`. `try_recv` doesn't wait when the queue is empty.
- `if let Some(mut future) = slot.take() { let waker = Waker::from(task.clone()); let mut cx = Context::from_waker(&waker); if future.as_mut().poll(&mut cx).is_pending() { *slot = Some(future); } }`

## Solution

```diff
     fn wake(self: Arc<Self>) {
-        todo!()
+        let _ = self.queue.send(self.clone());
@@
     pub fn run(&self) {
-        todo!()
+        while let Ok(task) = self.ready.try_recv() {
+            let mut slot = task.future.lock().unwrap();
+            if let Some(mut future) = slot.take() {
+                let waker = Waker::from(task.clone());
+                let mut cx = Context::from_waker(&waker);
+                if future.as_mut().poll(&mut cx).is_pending() {
+                    *slot = Some(future);
+                }
+            }
+        }
```

## Quiz

What does `wake()` do in your runtime?

- [ ] it polls the future right away
- [x] it puts the task back into the queue
- [ ] it starts a thread
- [ ] it throws the task away

`wake` only puts the task into the queue. The loop polls it later. So `wake` is fast, and every thread can call it.
