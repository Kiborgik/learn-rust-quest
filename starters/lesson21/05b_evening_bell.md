---
skill: Graceful shutdown | Take no new work, finish the old work, then stop.
crates: tokio
---
# The Evening Bell

> The evening bell rings. The clerk first sends all letters that are still in the box. **Then** the post office closes.

A server should stop in the right way. It takes no new work, finishes the old work, and then it stops. This is called a **graceful shutdown**. The loop for it often looks like this:

```rust
use std::time::Duration;
use tokio::sync::watch;
use tokio::time::interval;

# #[tokio::main]
# async fn main() {
let (rope, mut bell) = watch::channel(false);
let guard = tokio::spawn(async move {
    let mut rounds = 0;
    let mut clock = interval(Duration::from_millis(2));
    loop {
        tokio::select! {
            _ = clock.tick() => rounds += 1,
            _ = bell.changed() => break,
        }
    }
    rounds
});
tokio::time::sleep(Duration::from_millis(20)).await;
rope.send(true).unwrap();
println!("{} rounds, then home", guard.await.unwrap());
# }
```

- `select!` in a `loop` waits for both: for work and for the bell.
- `watch` is a channel with only **one** value, the newest one. Many tasks can wait for `changed()`, and all of them wake up.

## Task

`post_office` ignores the bell. It should stop when the bell rings. But first it has to send all letters that are already in the box. If all senders are gone, it should stop, too.

## Checks

```checks
use std::time::Duration;
use tokio::time::{sleep, timeout};

#[tokio::test(start_paused = true)]
works_all_day
    let (box_, letters) = mpsc::channel(8);
    let (_rope, bell) = watch::channel(false);
    let office = tokio::spawn(post_office(letters, bell));
    for name in ["Lumi", "Corro"] {
        box_.send(name.to_string()).await.unwrap();
        sleep(Duration::from_secs(60)).await;
    }
    drop(box_);
    office.await.unwrap() == ["Lumi", "Corro"]

#[tokio::test(start_paused = true)]
closes_when_the_bell_rings
    let (box_, letters) = mpsc::channel(8);
    let (rope, bell) = watch::channel(false);
    let office = tokio::spawn(post_office(letters, bell));
    box_.send("Lumi".to_string()).await.unwrap();
    sleep(Duration::from_secs(60)).await;
    rope.send(true).unwrap();
    let sent = timeout(Duration::from_secs(60), office).await.expect("the office doesn't stop").unwrap();
    sent == ["Lumi"]
    box_.is_closed()

#[tokio::test(start_paused = true)]
no_letter_stays_in_the_box
    let (box_, letters) = mpsc::channel(8);
    let (rope, bell) = watch::channel(false);
    for name in ["Lumi", "Corro", "Ferris"] {
        box_.send(name.to_string()).await.unwrap();
    }
    rope.send(true).unwrap();
    let sent = timeout(Duration::from_secs(60), post_office(letters, bell)).await.expect("the office doesn't stop");
    sent == ["Lumi", "Corro", "Ferris"]
```

## Hints

- `loop { tokio::select! { letter = letters.recv() => ..., _ = bell.changed() => break } }`
- `recv` gives an `Option`: `match letter { Some(letter) => sent.push(letter), None => break }`
- After the loop, empty the box without waiting: `while let Ok(letter) = letters.try_recv() { sent.push(letter); }`

## Solution

```diff src/lib.rs
 pub async fn post_office(mut letters: mpsc::Receiver<String>, mut bell: watch::Receiver<bool>) -> Vec<String> {
     let mut sent = Vec::new();
-    while let Some(letter) = letters.recv().await {
+    loop {
+        tokio::select! {
+            letter = letters.recv() => match letter {
+                Some(letter) => sent.push(letter),
+                None => break,
+            },
+            _ = bell.changed() => break,
+        }
+    }
+    while let Ok(letter) = letters.try_recv() {
```

## Quiz

The bell rings while `letters.recv()` is waiting inside of the `select!`. Can a letter get lost?

- [ ] yes, always
- [x] no, a letter leaves the box only when `recv` is ready and gives it to you
- [ ] only on a slow PC
- [ ] only if the box is full

The docs of `recv` say that it is "cancel safe". Not every function is. Look for these words before you use a function in a `select!`.
