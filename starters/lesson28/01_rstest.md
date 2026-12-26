---
skill: Table tests | With `rstest`, each case is a line of its own.
test crates: rstest
---
# Trial by Table

> The first judge has a long table of cases. She tests your code row by row, and some rows fail.

With the crate `rstest`, one test function can check many cases. Each case gets its own line in the result:

```rust
use rstest::{fixture, rstest};

fn double(n: u32) -> u32 {
    n * 2
}

#[rstest]
#[case(0, 0)]
#[case(7, 14)]
fn doubles(#[case] n: u32, #[case] expected: u32) {
    assert_eq!(double(n), expected);
}

#[fixture]
fn numbers() -> Vec<u32> {
    vec![1, 2, 3]
}

#[rstest]
fn has_three(numbers: Vec<u32>) {
    assert_eq!(numbers.len(), 3);
}
# fn main() {}
```

A **fixture** makes a value that your tests need. A test gets it as an argument with the same name.

Many bugs are at the limits: 99 and 100, 0, an empty list, the biggest number. So test these values first.

## Task

1. The table found mistakes in `rank`. Look at the rows that fail, and fix the code.
2. Write the fixture `party`: Ferris with 120 xp, Lumi with 1500 and Corro with 40.

## Checks

```checks
use crate::fixtures::party;
use rstest::rstest;

#[rstest]
#[case(0, Rank::Bronze)]
#[case(99, Rank::Bronze)]
#[case(100, Rank::Silver)]
#[case(499, Rank::Silver)]
#[case(500, Rank::Gold)]
#[case(999, Rank::Gold)]
#[case(1000, Rank::Legend)]
#[case(u32::MAX, Rank::Legend)]
fn ranks(#[case] xp: u32, #[case] expected: Rank) {
    assert_eq!(rank(xp), expected, "rank({xp})");
}

#[rstest]
fn party_ranks(party: Party) {
    assert_eq!(party.ranks(), [Rank::Silver, Rank::Legend, Rank::Bronze]);
}

#[rstest]
fn party_leader(party: Party) {
    assert_eq!(party.strongest(), Some("Lumi"));
}
```

## Hints

- 499 and 999 fail. `100..499` ends **before** 499.
- `100..500` and `500..1000`, just like `0..100`.
- `Party { members: vec![("Ferris".to_string(), 120), ("Lumi".to_string(), 1500), ("Corro".to_string(), 40)] }`

## Solution

```diff src/lib.rs
 pub fn rank(xp: u32) -> Rank {
     match xp {
         0..100 => Rank::Bronze,
-        100..499 => Rank::Silver,
-        500..999 => Rank::Gold,
+        100..500 => Rank::Silver,
+        500..1000 => Rank::Gold,
@@
     pub fn party() -> Party {
-        todo!()
+        Party { members: vec![("Ferris".to_string(), 120), ("Lumi".to_string(), 1500), ("Corro".to_string(), 40)] }
```

## Quiz

You have time for eight cases. Which ones?

- [ ] eight numbers from the middle
- [x] both sides of every limit, 0 and the maximum
- [ ] only values that work
- [ ] eight random ones

Often a number is wrong by one. You only see this directly next to a limit.
