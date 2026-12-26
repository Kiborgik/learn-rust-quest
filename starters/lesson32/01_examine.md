---
skill: Writing tests | A test is a function that panics if something is wrong.
uses: mimics.rs
---
# Your First Test

> There are many treasure chests in this vault. Some of them are mimics: monsters that look like a chest. You find them with good questions.

Until now, the game wrote the tests for you. In this region you write them.

A test is a function that **panics** if something is wrong:

```rust
fn double(n: i32) -> i32 {
    n * 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doubles() {
        assert_eq!(double(4), 8);
        assert!(double(-1) < 0, "a negative number stays negative");
    }
}
# fn main() {}
```

With `#[cfg(test)]`, Rust only builds this module for tests. The text after the comma is shown if the test fails.

But is it a **good** test? In this region you can find out. Your test gets a function as an argument. Sometimes this is the right function. Sometimes it is a **mimic**: a function with a bug. A good test passes with the right function and fails with every mimic.

## Task

`examine` tests a function that returns the bigger of two numbers. But four mimics pass this test. Add more `assert_eq!`, until every mimic fails. The right function still has to pass.

## Checks

```checks
use mimics::is_caught;

the_real_one_passes
    !is_caught(|| examine(bigger))

catches_the_one_that_always_takes_the_first
    is_caught(|| examine(|a, _| a))

catches_the_one_that_always_takes_the_second
    is_caught(|| examine(|_, b| b))

catches_the_one_that_takes_the_smaller
    is_caught(|| examine(|a, b| a.min(b)))

catches_the_one_that_ignores_the_minus
    is_caught(|| examine(|a, b| if a.abs() > b.abs() { a } else { b }))
```

## Hints

- With 7 and 7, every mimic gives the right answer. Test two different numbers.
- One mimic always returns the second number. You catch it if the first one is bigger: `assert_eq!(bigger(5, 1), 5);`
- Also test a negative number: `assert_eq!(bigger(-9, 2), 2);`

## Solution

```diff
 fn examine(bigger: fn(i32, i32) -> i32) {
     assert_eq!(bigger(7, 7), 7);
+    assert_eq!(bigger(5, 1), 5);
+    assert_eq!(bigger(-9, 2), 2);
```

## Quiz

All your tests pass. What do you know?

- [ ] the code has no bugs
- [x] the code is right for the values that you tested
- [ ] the code is fast
- [ ] you don't need more tests

A test can find a bug. But it can't prove that there are no bugs. So choose your values well.
