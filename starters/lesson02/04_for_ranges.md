---
skill: Ranges | `1..4` stops before the 4. `1..=4` takes it, too.
must: step_by
golden: with .rev()
---
# Counting Crystals

> The walls are full of crystals. A goblin wants to count them for you. But he is bad at math.

`for` goes through a range or an array, one value at a time:

```rust
for i in 1..4 {
    print!("{i} ");
}
for i in 1..=4 {
    print!("{i} ");
}
for coin in [10, 20] {
    print!("{coin} ");
}
```

`print!` works like `println!`, but stays on the line.

| Range | Gives |
|---|---|
| `1..4` | 1 2 3, the end is **not** included |
| `1..=4` | 1 2 3 4, the end is included |
| `(1..=4).rev()` | 4 3 2 1 |
| `(0..=10).step_by(5)` | 0 5 10 |

`return` ends the whole function, also in the middle of a loop.

New here: `todo!()` means "this part is missing". The code compiles, but the program stops with an error when it gets there. Such a stop is called a **panic**. Replace each `todo!()` with your code.

## Task

1. `crystals_up_to(n)` should add 1 + 2 + ... + n. The goblin forgets one crystal.
2. `sum_of_evens(n)` adds the even numbers up to and including `n`. Use `step_by`.
3. `highest_multiple(n, k)` is the largest number up to `n` that `k` divides, or 0. Count down with `rev` and `return` early.
4. `total_weight(gems)` adds up the array.

## Checks

```checks
crystals
    crystals_up_to(10) == 55
    crystals_up_to(1) == 1

evens
    sum_of_evens(10) == 30
    sum_of_evens(7) == 12

multiples
    highest_multiple(50, 7) == 49
    highest_multiple(20, 5) == 20
    highest_multiple(3, 5) == 0

weight
    total_weight([3, 1, 4, 1]) == 9
    total_weight([0, 0, 0, 0]) == 0
```

## Hints

- `1..n` stops before `n`. Write `1..=n`.
- `for i in (2..=n).step_by(2) { total += i; }`
- `for i in (1..=n).rev() { if i % k == 0 { return i; } }` and then `0` as the last line.
- `let mut sum = 0; for gem in gems { sum += gem; } sum`

## Solution

```diff
 fn crystals_up_to(n: u32) -> u32 {
     let mut total = 0;
-    for i in 1..n {
+    for i in 1..=n {
@@
 fn sum_of_evens(n: u32) -> u32 {
-    todo!()
+    let mut total = 0;
+    for i in (2..=n).step_by(2) {
+        total += i;
+    }
+    total
@@
 fn highest_multiple(n: u32, k: u32) -> u32 {
-    todo!()
+    for i in (1..=n).rev() {
+        if i % k == 0 {
+            return i;
+        }
+    }
+    0
@@
 fn total_weight(gems: [u32; 4]) -> u32 {
-    todo!()
+    let mut sum = 0;
+    for gem in gems {
+        sum += gem;
+    }
+    sum
```

## Quiz

What does this print?

```rust
for i in (0..10).step_by(4) {
    print!("{i} ");
}
```

- [x] `0 4 8`
- [ ] `4 8`
- [ ] `0 4 8 12`
- [ ] `0 4`

It starts at 0 and adds 4 each time. The next number is 12, but the range ends before 10.
