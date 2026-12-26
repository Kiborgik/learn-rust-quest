---
skill: Deadlocks | Hold a lock for as short a time as possible.
fight: phases 3 stings
---
# The Hive Queen

> "My code compiles," says the Queen. "Your compiler finds no mistake in it."

```art
               \   |   /
            .---\__|__/---.
           /   (o)   (o)   \
     ___   |      ___      |   ___
    /   \__\     '---'     /__/   \
   | ### \__'-._________.-'__/ ### |
    \_###___/ |=========| \___###_/
              |=========|
               \=======/
                \=====/
                 \===/
                  \_/
                   V
```

She is right: the code compiles, and it has no data races. But it has three bugs, and they happen to experts, too. Each round is one bug.

If a round never ends, the game stops it after 10 seconds.

## Task

**Round 1, old numbers.** `count_wings` loses wings, and a `Jar` can give away more honey than it has. Both read a value, wait a moment, and then use the **old** value. Read and write in one step.

**Round 2, waiting forever.** Two bees `trade` in opposite directions. Each one has one lock and waits for the other lock. Never hold two locks at the same time.

**Round 3, a lock that stays.** `melt` breaks wax into small pieces. It takes one piece from the queue and puts two pieces back. But at this moment, the queue is still locked. Why?

Don't remove `blink()`. It makes the bugs happen every time. Without it, you would see them only from time to time.

## Checks

```checks
phase_1_no_wing_is_lost
    count_wings(8) == 320

phase_1_the_jar_gives_only_what_it_has
    let jar = Jar::new(50);
    let paid = AtomicU32::new(0);
    thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| paid.fetch_add(if jar.take(10) { 10 } else { 0 }, Ordering::Relaxed));
        }
    });
    paid.into_inner() == 50
    jar.amount() == 0

phase_2_the_trade
    let (red, blue) = (Jar::new(100), Jar::new(100));
    thread::scope(|s| {
        s.spawn(|| (0..5).for_each(|_| assert!(trade(&red, &blue, 10))));
        s.spawn(|| (0..5).for_each(|_| assert!(trade(&blue, &red, 10))));
    });
    (red.amount(), blue.amount()) == (100, 100)
    !trade(&red, &blue, 500)

phase_3_the_melting
    melt(vec![5, 3], 4) == 8
    melt(vec![], 4) == 0
```

## Hints

- `fetch_add` reads and writes in one step. No other thread can come in between.
- In `take`, lock once and keep the guard until you are done: `let mut honey = self.honey.lock().unwrap(); blink(); if *honey < amount { return false; } ...`
- `trade` can use what the jar already offers: `if from.take(amount) { to.add(amount); true } else { false }`. One lock at a time.
- The guard from a `while let` line lives until the end of the loop body. Use `loop`, and take the piece in its own line: `let piece = queue.lock().unwrap().pop();`

## Solution

```diff
 fn count_wings(bees: u32) -> u32 {
     let wings = AtomicU32::new(0);
     thread::scope(|s| {
         for _ in 0..bees {
             s.spawn(|| {
                 for _ in 0..20 {
-                    let seen = wings.load(Ordering::SeqCst);
                     blink();
-                    wings.store(seen + 2, Ordering::SeqCst);
+                    wings.fetch_add(2, Ordering::SeqCst);
@@
     fn take(&self, amount: u32) -> bool {
-        if self.amount() < amount {
+        let mut honey = self.honey.lock().unwrap();
+        blink();
+        if *honey < amount {
             return false;
         }
-        blink();
-        let mut honey = self.honey.lock().unwrap();
-        *honey = honey.saturating_sub(amount);
+        *honey -= amount;
@@
 fn trade(from: &Jar, to: &Jar, amount: u32) -> bool {
-    let mut from = from.honey.lock().unwrap();
-    blink();
-    let mut to = to.honey.lock().unwrap();
-    if *from < amount {
+    if !from.take(amount) {
         return false;
     }
-    *from -= amount;
-    *to += amount;
+    blink();
+    to.add(amount);
@@
 fn melt(wax: Vec<u32>, bees: usize) -> u32 {
     let queue = Mutex::new(wax);
     let drops = AtomicU32::new(0);
     thread::scope(|s| {
         for _ in 0..bees {
             s.spawn(|| {
-                while let Some(piece) = queue.lock().unwrap().pop() {
+                loop {
+                    let piece = queue.lock().unwrap().pop();
+                    let Some(piece) = piece else { return };
```

## Quiz

`while let Some(x) = queue.lock().unwrap().pop() { work(x); }` runs on four threads. How many work at the same time?

- [ ] four
- [x] one
- [ ] two
- [ ] none, it doesn't compile

The guard lives until the end of the body, so all other threads wait. If `work` also needs the queue, the program waits forever.

## Victory

You have finished the core of Rust. Everything after this uses what you already know.
