---
skill: Control flow | `if`, `match` and loops decide which line runs next.
fight: phases 3 rounds
---
# The Cave Troll

> A troll stands in front of the exit. It fights three rounds, one after the other.

```art
           .-"""""-.
          /  _   _  \
         |  (o) (o)  |
      __ |     L     | __
     /  \ \  \___/  / /  \
    /    \ '-.___.-' /    \
   |  |\  \__/   \__/  /|  |
   |  | \     [_]     / |  |
   (__)  |   _____   |  (__)
         |__|     |__|
```

The next round starts when you win the one before. So begin at the top.

## Task

**Round 1, the chant.** `troll_chant(n)` gives the number as text. But multiples of 3 give "Stomp", multiples of 5 "Roar", and multiples of both "StompRoar". Make the text with `n.to_string()` and `"Stomp".to_string()`.

**Round 2, the stomp.**

- `sum_of_multiples(limit)` adds all numbers **below** `limit` that 3 or 5 divides.
- `collatz_steps(n)` counts steps until `n` is 1. An even `n` becomes n / 2, an odd one 3 × n + 1.

**Round 3, the roar.**

- `grade(score)`: 90 to 100 is 'S', 75 to 89 'A', 50 to 74 'B', 0 to 49 'C', anything else '?'.
- `first_square_above(n)` is the smallest square number above `n`. A `loop` with `break` fits well.

## Checks

```checks
phase_1_chant
    troll_chant(1) == "1"
    troll_chant(3) == "Stomp"
    troll_chant(10) == "Roar"
    troll_chant(30) == "StompRoar"
    troll_chant(98) == "98"

phase_2_multiples
    sum_of_multiples(10) == 23
    sum_of_multiples(1000) == 233168
    sum_of_multiples(1) == 0

phase_2_collatz
    collatz_steps(1) == 0
    collatz_steps(6) == 8
    collatz_steps(27) == 111

phase_3_grades
    grade(100) == 'S'
    grade(90) == 'S'
    grade(89) == 'A'
    grade(50) == 'B'
    grade(0) == 'C'
    grade(101) == '?'

phase_3_squares
    first_square_above(10) == 16
    first_square_above(16) == 25
    first_square_above(0) == 1
```

## Hints

- Check "both" first: `if n % 15 == 0`. After it come 3 and 5.
- Parameters can't change unless you say so: `fn collatz_steps(mut n: u64) -> u32`
- `while n != 1 { n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 }; steps += 1; }`
- `let mut i = 1; loop { if i * i > n { break i * i; } i += 1; }`

## Solution

```diff
 fn troll_chant(n: u32) -> String {
-    todo!()
+    if n % 15 == 0 {
+        "StompRoar".to_string()
+    } else if n % 3 == 0 {
+        "Stomp".to_string()
+    } else if n % 5 == 0 {
+        "Roar".to_string()
+    } else {
+        n.to_string()
+    }
@@
 fn sum_of_multiples(limit: u32) -> u32 {
-    todo!()
+    let mut sum = 0;
+    for n in 1..limit {
+        if n % 3 == 0 || n % 5 == 0 {
+            sum += n;
+        }
+    }
+    sum
 }

-fn collatz_steps(n: u64) -> u32 {
-    todo!()
+fn collatz_steps(mut n: u64) -> u32 {
+    let mut steps = 0;
+    while n != 1 {
+        n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
+        steps += 1;
+    }
+    steps
@@
 fn grade(score: u32) -> char {
-    todo!()
+    match score {
+        90..=100 => 'S',
+        75..=89 => 'A',
+        50..=74 => 'B',
+        0..=49 => 'C',
+        _ => '?',
+    }
@@
 fn first_square_above(n: u32) -> u32 {
-    todo!()
+    let mut i = 1;
+    loop {
+        if i * i > n {
+            break i * i;
+        }
+        i += 1;
+    }
```

## Quiz

Which line does **not** compile?

- [ ] `let a = loop { break 5; };`
- [ ] `let b = if true { 1 } else { 2 };`
- [ ] `let c = while false { };`
- [x] `let d = if 1 { 1 } else { 2 };`

The condition `1` is a number, not a `bool`. A `while` loop gives `()`. That isn't useful, but it compiles.
