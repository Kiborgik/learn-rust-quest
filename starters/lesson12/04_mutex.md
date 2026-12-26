---
skill: Mutex | Lock the `Mutex` to use its value. The guard unlocks it.
---
# One Key

> There is one jar of honey and one key. Only the bee with the key can open the jar. Then it gives the key to the next bee.

With a `Mutex`, only one thread at a time can use a value. The value is **inside** of the `Mutex`, so you always have to lock it first:

```rust
use std::sync::Mutex;

let honey = Mutex::new(10);
{
    let mut guard = honey.lock().unwrap();
    *guard += 5;
}
*honey.lock().unwrap() += 1;
println!("{}", honey.lock().unwrap());
```

- `lock` waits until the value is free, and gives you a **guard**.
- The lock opens again when the guard goes away. There is no `unlock`.
- Don't lock again while you still have the first guard. Then the thread waits forever. This is called a **deadlock**.

## Task

1. `deposit` changes the honey without a lock.
2. `withdraw` takes the amount if there is enough. It returns `true` if it worked.
3. `royal_tax` takes a tenth of the jar and returns it. Lock only **once**.

## Checks

```checks
depositing
    let jar = Jar::new(100);
    jar.deposit(50);
    jar.amount() == 150

withdrawing
    let jar = Jar::new(100);
    jar.withdraw(30)
    !jar.withdraw(500)
    jar.amount() == 70

taxes
    let jar = Jar::new(155);
    jar.royal_tax() == 15
    jar.amount() == 140
```

## Hints

- `*self.honey.lock().unwrap() += amount;`
- `let mut honey = self.honey.lock().unwrap(); if *honey < amount { return false; } *honey -= amount; true`
- `let mut honey = self.honey.lock().unwrap(); let tax = *honey / 10; *honey -= tax; tax`

## Solution

```diff
     fn deposit(&self, amount: u32) {
-        self.honey += amount;
+        *self.honey.lock().unwrap() += amount;
@@
     fn withdraw(&self, amount: u32) -> bool {
-        todo!()
+        let mut honey = self.honey.lock().unwrap();
+        if *honey < amount {
+            return false;
+        }
+        *honey -= amount;
+        true
@@
     fn royal_tax(&self) -> u32 {
-        todo!()
+        let mut honey = self.honey.lock().unwrap();
+        let tax = *honey / 10;
+        *honey -= tax;
+        tax
```

## Quiz

When does the lock of a `Mutex` open again?

- [ ] when you call `unlock`
- [x] when the guard goes away
- [ ] after a while
- [ ] at the end of the program

The guard has a `Drop`, see region 11. So the lock always opens, also after an early `return`.
