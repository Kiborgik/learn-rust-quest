---
skill: Dependency injection | Take the clock or the dice as an argument.
---
# A Clock for Tests

> The inn takes 10 gold per night. The judge wants to test a bill for two nights, but she can't wait for two days.

Some code is hard to test, because it needs the time, a random number or a server. So don't use these things directly. Write a trait for them, and take them **as an argument**:

```rust
trait Dice {
    fn roll(&mut self) -> u32;
}

struct Game<D: Dice> {
    dice: D,
}

impl<D: Dice> Game<D> {
    fn attack(&mut self) -> &'static str {
        if self.dice.roll() == 20 { "critical hit" } else { "hit" }
    }
}

struct AlwaysTwenty;

impl Dice for AlwaysTwenty {
    fn roll(&mut self) -> u32 {
        20
    }
}

println!("{}", Game { dice: AlwaysTwenty }.attack());
```

The real program uses real dice. The test uses a **fake** that always returns 20. `Game` works with both.

## Task

The inn always uses the clock of the PC. Change it, so that `Inn::new(clock)` takes any `Clock`. The prices stay the same.

## Checks

```checks
use std::cell::Cell;
use std::rc::Rc;

#[derive(Clone, Default)]
struct FakeClock(Rc<Cell<u64>>);

impl FakeClock {
    fn advance(&self, secs: u64) {
        self.0.set(self.0.get() + secs);
    }
}

impl Clock for FakeClock {
    fn now(&self) -> u64 {
        self.0.get()
    }
}

short_stay
    let clock = FakeClock::default();
    let mut inn = Inn::new(clock.clone());
    inn.check_in("Ferris");
    clock.advance(3600);
    inn.check_out("Ferris") == Some(10)
    assert_eq!(inn.check_out("Ferris"), None, "already left");

long_stay
    let clock = FakeClock::default();
    let mut inn = Inn::new(clock.clone());
    inn.check_in("Lumi");
    clock.advance(2 * DAY);
    inn.check_in("Corro");
    clock.advance(1);
    inn.check_out("Lumi") == Some(30)
    inn.check_out("Corro") == Some(10)

real_clock_still_works
    let mut inn = Inn::new(SystemClock);
    inn.check_in("Ferris");
    inn.check_out("Ferris") == Some(10)
```

## Hints

- `pub struct Inn<C: Clock> { clock: C, guests: HashMap<String, u64> }`
- `impl<C: Clock> Inn<C> { pub fn new(clock: C) -> Self { Inn { clock, guests: HashMap::new() } } ... }`
- Replace `SystemClock.now()` with `self.clock.now()`. It is there twice.

## Solution

```diff src/lib.rs
     fn now(&self) -> u64 {
         SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs()
     }
 }

-pub struct Inn {
+pub struct Inn<C: Clock> {
+    clock: C,
@@
-impl Inn {
-    pub fn new() -> Inn {
-        Inn { guests: HashMap::new() }
+impl<C: Clock> Inn<C> {
+    pub fn new(clock: C) -> Self {
+        Inn { clock, guests: HashMap::new() }
@@
     pub fn check_in(&mut self, hero: &str) {
-        self.guests.insert(hero.to_string(), SystemClock.now());
+        self.guests.insert(hero.to_string(), self.clock.now());
@@
     pub fn check_out(&mut self, hero: &str) -> Option<u64> {
         let since = self.guests.remove(hero)?;
-        let stayed = SystemClock.now() - since;
+        let stayed = self.clock.now() - since;
```

## Quiz

Your code needs the time. How can you test it?

- [ ] let the test sleep
- [x] take the clock as an argument, so that a test can use its own
- [ ] change the clock of the PC
- [ ] put the time into a global variable

This is called **dependency injection**. It is a long name for a simple idea: take it as an argument.
