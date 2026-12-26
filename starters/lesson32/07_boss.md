---
skill: Tests that find bugs | A good test fails when somebody breaks the code.
uses: mimics.rs mimic_king.rs
fight: score 12 mimics
---
# The Mimic King

> Thirteen golden chests stand in a circle. "Only one of them is a real chest," says the Mimic King. "The other twelve are my family, and they are hungry."

```art
             .--------------------------.
            /  .----------------------.  \
           /  /    (o)          (o)    \  \
          |  |                          |  |
          |  |__________________________|  |
          |  V  V  V  V  V  V  V  V  V  V  |
           \                              /
            )   ~ ~ ~ ~~ ~ ~ ~~ ~ ~ ~    (
           /  A  A  A  A  A  A  A  A  A  A \
          |  .----------------------------. |
          |  |      _                     | |
          |  |     | |  M I N E           | |
          |  |     |_|                    | |
          |__|____________________________|_|
```

Every chest has a function `merge`. It takes two **sorted** lists and returns one sorted list with all the numbers. Twelve of these functions have a bug.

You don't have to fix them. You only write a good test. Each mimic that passes your test is one HP. The log gives you a clue for up to three of them.

The right function has to pass. If it fails, all mimics get away.

## Task

Write `examine`, so that no mimic gets away. A few good tests are enough.

Don't look into `mimic_king.rs`. The bugs are in there.

## Checks

```checks
the_fight
    HP: mimic_king::escaped(examine)
```

## Hints

- One big test catches many of them: use the same number twice, a negative number, a zero, a very big number, and more than four numbers.
- What should `merge(&[1, 4, 4], &[-5, 0, 2000])` return?
- Then test empty lists: first an empty list on the left, then an empty list on the right.

## Solution

```diff
 fn examine(merge: fn(&[i32], &[i32]) -> Vec<i32>) {
     assert_eq!(merge(&[2], &[]), [2]);
+    assert_eq!(merge(&[], &[2]), [2]);
+    assert_eq!(merge(&[1, 4, 4], &[-5, 0, 2000]), [-5, 0, 1, 4, 4, 2000]);
```

## Quiz

What did the mimics test?

- [ ] the function `merge`
- [x] your tests
- [ ] the compiler
- [ ] your PC

Real teams do this, too. The tool `cargo-mutants` makes many small changes in your code and runs your tests. If all tests still pass, you need a better test.
