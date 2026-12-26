---
skill: Property tests | `proptest` checks a rule with hundreds of random values.
test crates: proptest
---
# Trial by Chaos

> The second judge has no table. She tries hundreds of random values. Then she shows you the smallest one that breaks your code.

A normal test checks the values that you thought of. `proptest` checks a **rule** with hundreds of random values:

```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn turning_twice_changes_nothing(list in prop::collection::vec(any::<u8>(), 0..50)) {
        let mut twice = list.clone();
        twice.reverse();
        twice.reverse();
        prop_assert_eq!(twice, list);
    }
}
# fn main() {}
```

- `n in 0..100_u32` takes numbers from a range. `any::<i64>()` takes any `i64`.
- If a value fails, `proptest` looks for a smaller one that fails, too. This is called **shrinking**. So you see "1 gold for 2 heroes" instead of "83712 gold for 41 heroes".

Good rules are: if you do something and undo it, you get the old value. The sum stays the same. The result is always in a range. The code never panics.

## Task

The tests found a mistake in both functions. Read the small examples in the result, and fix the code.

- `split` shares the gold between `n` heroes. No coin is lost. If some coins are left over, the first heroes get one more.
- `clamp_level` always returns a number from 1 to 99.

## Checks

```checks
use proptest::prelude::*;

an_example
    split(10, 3) == [4, 3, 3]

proptest! {
    #[test]
    fn no_coin_is_lost(total in 0u32..100_000, n in 1u32..50) {
        let shares = split(total, n);
        prop_assert_eq!(shares.len(), n as usize);
        prop_assert_eq!(shares.iter().sum::<u32>(), total);
    }

    #[test]
    fn shares_are_fair(total in 0u32..100_000, n in 1u32..50) {
        let shares = split(total, n);
        let min = *shares.iter().min().unwrap();
        let max = *shares.iter().max().unwrap();
        prop_assert!(max - min <= 1, "shares differ by more than 1: {:?}", shares);
        prop_assert!(shares.is_sorted_by(|a, b| a >= b), "extra coins go first: {:?}", shares);
    }

    #[test]
    fn levels_stay_in_range(level in any::<i64>()) {
        let l = clamp_level(level);
        prop_assert!((1..=99).contains(&l), "clamp_level({}) = {}", level, l);
    }
}
```

## Hints

- 1 gold for 2 heroes gives `[0, 0]`. The missing coin is `total % n`.
- `let (share, extra) = (total / n, total % n); (0..n).map(|i| if i < extra { share + 1 } else { share }).collect()`
- `as u8` cuts off big numbers. So use `clamp` first, and change the type after that: `level.clamp(1, 99) as u8`

## Solution

```diff src/lib.rs
 pub fn split(total: u32, n: u32) -> Vec<u32> {
-    let share = total / n;
-    vec![share; n as usize]
+    let (share, extra) = (total / n, total % n);
+    (0..n).map(|i| if i < extra { share + 1 } else { share }).collect()
@@
 pub fn clamp_level(level: i64) -> u8 {
-    (level.max(1) as u8).min(99)
+    level.clamp(1, 99) as u8
```

## Quiz

`proptest` finds a value that fails. Then it goes on for a while. Why?

- [ ] it wants to find all problems
- [x] it looks for a smaller value that fails, too, because that is easier to understand
- [ ] it repairs your code
- [ ] it checks if the problem goes away

With "total = 1, n = 2" you see the mistake at once. `proptest` also stores the bad values in a file and tries them first the next time.
