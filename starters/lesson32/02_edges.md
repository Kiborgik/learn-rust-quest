---
skill: Testing the limits | Most bugs are at a limit, so test both sides of it.
uses: mimics.rs
---
# Test the Limits

> The mimics in this room are right most of the time. Each of them makes only one small mistake.

Many bugs are at a **limit**: somebody writes `<` instead of `<=`, or counts one too many. So test both sides of every limit.

If you have many tests of the same kind, write a table and a loop:

```rust
fn is_night(hour: u32) -> bool {
    !(6..22).contains(&hour)
}

for (hour, expected) in [(5, true), (6, false), (21, false), (22, true)] {
    assert_eq!(is_night(hour), expected, "at {hour}");
}
```

The text at the end is important. Without it you only see "left: true, right: false", but not the hour.

## Task

The price of a ticket depends on the age. Under 6 it is free. From 6 to 17 it costs 5 gold, from 18 to 64 it costs 10 gold, and from 65 it costs 7 gold.

There are six mimics. Each of them is wrong for exactly one age. Catch all of them.

## Checks

```checks
use mimics::is_caught;

the_real_one_passes
    !is_caught(|| examine(ticket))

catches_the_one_that_is_free_for_too_long
    is_caught(|| examine(|age| if age == 6 { 0 } else { ticket(age) }))

catches_the_one_that_is_not_free_long_enough
    is_caught(|| examine(|age| if age == 5 { 5 } else { ticket(age) }))

catches_the_one_with_the_adult_price_too_late
    is_caught(|| examine(|age| if age == 18 { 5 } else { ticket(age) }))

catches_the_one_with_the_adult_price_too_early
    is_caught(|| examine(|age| if age == 17 { 10 } else { ticket(age) }))

catches_the_one_with_the_senior_price_too_late
    is_caught(|| examine(|age| if age == 65 { 10 } else { ticket(age) }))

catches_the_one_with_the_senior_price_too_early
    is_caught(|| examine(|age| if age == 64 { 7 } else { ticket(age) }))
```

## Hints

- There are three limits, and each one has two sides.
- 5 and 6, 17 and 18, 64 and 65.
- `for (age, price) in [(5, 0), (6, 5), (17, 5), (18, 10), (64, 10), (65, 7)] { assert_eq!(ticket(age), price, "age {age}"); }`

## Solution

```diff
 fn examine(ticket: fn(u32) -> u32) {
-    assert_eq!(ticket(30), 10);
+    for (age, price) in [(5, 0), (6, 5), (17, 5), (18, 10), (64, 10), (65, 7)] {
+        assert_eq!(ticket(age), price, "age {age}");
+    }
```

## Quiz

A function accepts 1 to 99. Which four values do you test first?

- [ ] 10, 20, 30 and 40
- [x] 0, 1, 99 and 100
- [ ] 1, 2, 3 and 4
- [ ] 50 and three random ones

1 and 99 must work, 0 and 100 must fail. These four values find more bugs than forty values from the middle.
