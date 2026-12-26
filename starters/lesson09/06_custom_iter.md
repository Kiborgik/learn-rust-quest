---
skill: Your own iterator | Write `next`, and you get all other methods for free.
golden: with .take_while
---
# Your Own Iterator

> You write only one method: `next`. Then your type can do everything that an iterator can do.

Any type can be an iterator. Write `next`, and you get `map`, `filter`, `sum` and all the others for free:

```rust
struct Countdown {
    n: u32,
}

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.n == 0 {
            return None;
        }
        self.n -= 1;
        Some(self.n + 1)
    }
}

let v: Vec<u32> = Countdown { n: 3 }.collect();
let even: u32 = Countdown { n: 4 }.filter(|x| x % 2 == 0).sum();
println!("{v:?} {even}");
```

`type Item` is the type of the items.

An iterator can also be **endless**. Then you can't collect all of it. `take(10)` or `take_while(|&x| x < 100)` stop it.

## Task

1. `Fibonacci` never ends: 0, 1, 1, 2, 3, 5, 8... Each number is the sum of the two before.
2. In `Steps`, one line is missing. Every iterator needs it.
3. `even_fibs_below(limit)` adds up the even Fibonacci numbers below the limit.

## Checks

```checks
fibonacci
    let v: Vec<u64> = Fibonacci::new().take(10).collect();
    v == vec![0, 1, 1, 2, 3, 5, 8, 13, 21, 34]

steps
    let v: Vec<u32> = Steps { pos: 2, end: 11, step: 3 }.collect();
    v == vec![2, 5, 8]
    Steps { pos: 0, end: 10, step: 5 }.map(|x| x * 2).sum::<u32>() == 10

even_fibs
    even_fibs_below(10) == 10
    even_fibs_below(4_000_000) == 4_613_732
```

## Hints

- `let value = self.current; self.current = self.next; self.next += value; Some(value)`
- `type Item = u32;`
- `Fibonacci::new().take_while(|&x| x < limit).filter(|x| x % 2 == 0).sum()`

## Solution

```diff
     fn next(&mut self) -> Option<u64> {
-        todo!()
+        let value = self.current;
+        self.current = self.next;
+        self.next += value;
+        Some(value)
@@
 impl Iterator for Steps {
+    type Item = u32;
+
@@
 fn even_fibs_below(limit: u64) -> u64 {
-    todo!()
+    Fibonacci::new().take_while(|&x| x < limit).filter(|x| x % 2 == 0).sum()
```

## Quiz

You wrote only `next`. Where do `map`, `filter` and `sum` come from?

- [ ] the compiler writes them for every new type
- [x] they are ready-made methods of the trait, and they all call `next`
- [ ] from `Vec`
- [ ] you still have to derive them

These are default methods, like in region 8. There are more than 70 of them.
