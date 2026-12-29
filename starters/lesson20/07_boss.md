---
skill: Waiting well | Ask all at once, and poll only when a waker calls.
uses: oracle.rs
fight: score 200 sand
---
# The Oracle of Later

> You have twenty questions. The Oracle answers every one of them, but later.

```art
              _____________________
             |_____________________|
              \  .  .  .  .  .  . /
               \  . .-------. .  /
                \  /  (( o )) \ /
                 \ '---------' /
                  \  . . . .  /
                   \  . . .  /
                    \  . .  /
                     \  .  /
                      ) : (
                     /  :  \
                    /   :   \
                   /    :    \
                  /   . : .   \
                 /  ..:::::..  \
                / .:::::::::::. \
              _/_________________\_
             |_____________________|
```

**You have 10 turns.** The Oracle thinks for one turn, then it answers. It can think about many questions in the same turn. If you ask only one question per turn, you need 20 turns. Every turn after the tenth costs you 10 HP.

**You can't poll too often.** For 20 questions, 40 polls are enough. Every poll more costs you one HP.

The code makes both mistakes. It asks one question after the other, and it polls each one again and again without a pause.

## Task

Write a new `ask_all`. The Oracle should think about all questions **at the same time**. Poll a question again only after **its waker** was called. Two polls for each question are enough: one to ask, and one to get the answer.

The answers come back in the order of the questions.

## Checks

```checks
use oracle::Oracle;

answers_in_order
    ask_all(Oracle::default().questions(4)) == [0, 7, 14, 21]

nothing_to_ask
    ask_all(Vec::new()).is_empty()

the_fight
    let oracle = Oracle::default();
    ask_all(oracle.questions(20));
    let (turns, looks) = (oracle.turns(), oracle.looks());
    println!("Turns: {turns}. You have 10.");
    println!("You polled {looks} times. 40 polls are enough.");
    HP: (10 * turns.saturating_sub(10)).min(100) + looks.saturating_sub(40).min(100)
```

## Hints

- You need one waker for each question: `struct Bell { number: usize, rung: Sender<usize> }`. Its `wake` sends the number: `let _ = self.rung.send(self.number);`
- Send every number once at the start. Then `let number = bells.recv().unwrap();` sleeps until a waker is called.
- Poll only that one: `let waker = Waker::from(Arc::new(Bell { number, rung: rung.clone() }));` and `Pin::new(&mut questions[number]).poll(&mut cx)`
- Keep the answers in `vec![None; questions.len()]` and go on `while answers.contains(&None)`. At the end: `answers.into_iter().flatten().collect()`

## Solution

```diff
 mod oracle;

 use oracle::{Oracle, Question};
 use std::pin::Pin;
-use std::task::{Context, Poll, Waker};
+use std::sync::Arc;
+use std::sync::mpsc::{Sender, channel};
+use std::task::{Context, Poll, Wake, Waker};

+struct Bell {
+    number: usize,
+    rung: Sender<usize>,
+}
+
+impl Wake for Bell {
+    fn wake(self: Arc<Self>) {
+        let _ = self.rung.send(self.number);
+    }
+}
+
 fn ask_all(mut questions: Vec<Question>) -> Vec<u32> {
-    let mut cx = Context::from_waker(Waker::noop());
-    let mut answers = Vec::new();
-    for question in &mut questions {
-        loop {
-            if let Poll::Ready(answer) = Pin::new(&mut *question).poll(&mut cx) {
-                answers.push(answer);
-                break;
-            }
+    let (rung, bells) = channel();
+    for number in 0..questions.len() {
+        let _ = rung.send(number);
+    }
+    let mut answers = vec![None; questions.len()];
+    while answers.contains(&None) {
+        let number = bells.recv().unwrap();
+        let waker = Waker::from(Arc::new(Bell { number, rung: rung.clone() }));
+        let mut cx = Context::from_waker(&waker);
+        if let Poll::Ready(answer) = Pin::new(&mut questions[number]).poll(&mut cx) {
+            answers[number] = Some(answer);
         }
     }
-    answers
+    answers.into_iter().flatten().collect()
```

## Quiz

What does a runtime like `tokio` add to what you just built?

- [ ] the trait `Future`
- [x] timers and the network, which call the wakers, and several threads
- [ ] the word `async`
- [ ] `Pin`

Rust itself has futures and `await`. The runtime has the loop, the timers and the network. You wrote such a loop now.
