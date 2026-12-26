---
skill: Overflow | `+` and `*` can overflow. `checked_mul` tells you.
test crates: insta mockall proptest rstest
fight: tests charges
---
# The Iron Judge

> "The code of the guild vault has four mistakes," says the Iron Judge. "I have tests for all of them. Repair the code, or I throw it away."

```art
                   _____________
                  /  _________  \
                 /  /  _   _  \  \
                |  |  (#) (#)  |  |
                |  |     ^     |  |
                |  |  _______  |  |
                 \  \ ''''''' /  /
                __\  \_______/  /__
               /   \___________/   \
              /  |    |  |  |    |  \
             /   |    |  |  |    |   \      ____
            |____|____|__|__|____|____|    |    |==#
            |                         |    |____|
            |   G U I L T Y   ?       |      ||
            |_________________________|    __||__
```

Each test that fails is one charge. Its name tells you what the vault should do. The tests use all four tools of this region:

| Tool | Look at |
|---|---|
| `rstest` | the row that fails |
| `proptest` | the smallest value that fails |
| `mockall` | the call that came too often |
| `insta` | the lines with `-` and `+` |

The tests are right. The code is wrong.

## Task

The vault should work like this:

- You get 1 % interest for every **full** week. Six days are not a full week.
- Gold is never lost, even if it is a very big number.
- The herald only announces deposits of `BIG_DEPOSIT` or more.
- The statement is sorted by day. If the day is the same, sort by name.

## Checks

```checks
use proptest::prelude::*;
use rstest::rstest;
use std::cell::Cell;
use std::rc::Rc;

#[derive(Clone, Default)]
struct FakeClock(Rc<Cell<u32>>);

impl FakeClock {
    fn set(&self, day: u32) {
        self.0.set(day);
    }
}

impl Clock for FakeClock {
    fn today(&self) -> u32 {
        self.0.get()
    }
}

fn quiet() -> MockHerald {
    let mut herald = MockHerald::new();
    herald.expect_announce().return_const(());
    herald
}

#[rstest]
#[case(0, 0, 0)]
#[case(0, 6, 0)]
#[case(0, 7, 1)]
#[case(3, 16, 1)]
#[case(3, 17, 2)]
#[case(10, 80, 10)]
fn counts_only_full_weeks(#[case] from: u32, #[case] to: u32, #[case] weeks: u32) {
    assert_eq!(full_weeks(from, to), weeks, "full_weeks({from}, {to})");
}

pays_interest_after_each_full_week
    let clock = FakeClock::default();
    let mut vault = Vault::new(clock.clone(), quiet());
    vault.deposit("Ferris", 1000).unwrap();
    clock.set(13);
    vault.worth("Ferris") == 1010
    clock.set(14);
    vault.worth("Ferris") == 1020

proptest! {
    #[test]
    fn never_loses_gold(gold in 1u32..=u32::MAX, days in 0u32..10_000) {
        let clock = FakeClock::default();
        let mut vault = Vault::new(clock.clone(), quiet());
        vault.deposit("Ferris", gold).unwrap();
        clock.set(days);
        let now = vault.worth("Ferris");
        prop_assert!(now >= gold as u64, "worth {} < deposit {}", now, gold);
        clock.set(days + 7);
        prop_assert!(vault.worth("Ferris") >= now, "worth went down over time");
    }
}

announces_only_big_deposits
    let mut herald = MockHerald::new();
    herald.expect_announce().withf(|m: &str| m == "Lumi stored 700 gold!").times(1).return_const(());
    let mut vault = Vault::new(FakeClock::default(), herald);
    vault.deposit("Ferris", 20).unwrap();
    vault.deposit("Lumi", 700).unwrap();
    vault.deposit("Corro", 499).unwrap();
    vault.deposit("Zed", 0) == Err("nothing to deposit".to_string())

sorts_the_statement_by_day_and_name
    let clock = FakeClock::default();
    let mut vault = Vault::new(clock.clone(), quiet());
    vault.deposit("Zed", 20).unwrap();
    clock.set(2);
    vault.deposit("Ferris", 50).unwrap();
    vault.deposit("Ada", 700).unwrap();
    clock.set(9);
    insta::assert_snapshot!(vault.statement(), @r"
    day   0  Zed         20
    day   2  Ada        700
    day   2  Ferris      50
    total               770
    ");
```

## Hints

- Full weeks round **down**: `(to - from) / 7`
- For a rich hero, `d.gold * weeks` is too big for a `u32`. Change to `u64` **before** you calculate: `let gold = u64::from(d.gold);`
- `if gold >= BIG_DEPOSIT { ... }` around the call to the herald.
- Sort by a tuple: `sorted.sort_by_key(|d| (d.day, &d.hero));`

## Solution

```diff src/lib.rs
 pub fn full_weeks(from: u32, to: u32) -> u32 {
-    (to - from + 6) / 7
+    (to - from) / 7
@@
     pub fn deposit(&mut self, hero: &str, gold: u32) -> Result<(), String> {
         if gold == 0 {
             return Err("nothing to deposit".to_string());
         }
         let day = self.clock.today();
         self.deposits.push(Deposit { hero: hero.to_string(), gold, day });
-        self.herald.announce(&format!("{hero} stored {gold} gold!"));
+        if gold >= BIG_DEPOSIT {
+            self.herald.announce(&format!("{hero} stored {gold} gold!"));
+        }
@@
     pub fn worth(&self, hero: &str) -> u64 {
         let today = self.clock.today();
         self.deposits
             .iter()
             .filter(|d| d.hero == hero)
             .map(|d| {
-                let weeks = full_weeks(d.day, today);
-                (d.gold + d.gold * weeks / 100) as u64
+                let gold = u64::from(d.gold);
+                let weeks = u64::from(full_weeks(d.day, today));
+                gold + gold * weeks / 100
@@
     pub fn statement(&self) -> String {
         let mut sorted: Vec<&Deposit> = self.deposits.iter().collect();
-        sorted.sort_by(|a, b| a.hero.cmp(&b.hero));
+        sorted.sort_by_key(|d| (d.day, &d.hero));
```

## Quiz

In a debug build, a calculation with `u32` gives a number that is too big. What happens?

- [ ] it starts again at 0, and nobody notices
- [x] it panics
- [ ] it stays at the maximum
- [ ] it turns into a `u64`

In a release build there is no panic, and the number starts again at 0. So maybe you only see this bug in the real program. If a number can be too big, use `checked_mul`.
