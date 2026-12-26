---
skill: Safety contracts | `# Safety` lists what you have to promise.
---
# The Contract

> Every magic scroll in this cellar has a rule. If you break the rule, nobody warns you. So read the rule first.

An `unsafe fn` has a rule that the compiler can't check. You find it in the docs under `# Safety`. This rule is called the **contract**. If you call the function, you have to keep it:

```rust
/// # Safety
/// `i` must be smaller than `v.len()`.
unsafe fn get_fast(v: &[u32], i: usize) -> u32 {
    // SAFETY: the caller promised that i is smaller than v.len().
    unsafe { *v.get_unchecked(i) }
}
# fn main() {
let v = [5, 6, 7];
let i = 2;
if i < v.len() {
    // SAFETY: checked one line above.
    println!("{}", unsafe { get_fast(&v, i) });
}
# }
```

If you break the contract, you get no error and no panic. This is called **undefined behavior**: anything can happen. Maybe everything looks fine today, and the program fails next week.

So write a safe function around it that checks the rule first. Then the rest of your program can't break it.

The tool Miri finds many of these mistakes: `cargo +nightly miri test`

## Task

The contract of `sum_first_unchecked`: `n` must not be bigger than `v.len()`.

1. `sum_first` checks this already. But the call needs an `unsafe` block.
2. `average_first` returns the average of the first `n` values, rounded down. If `n` is 0 or too big, return `None`. Use `sum_first`.
3. Write the contract above `sum_first_unchecked`, like in the example. No test checks this.

## Checks

```checks
sums
    let gold = [5, 10, 20, 40];
    sum_first(&gold, 0) == Some(0)
    sum_first(&gold, 3) == Some(35)
    sum_first(&gold, 4) == Some(75)
    sum_first(&gold, 5) == None

averages
    let gold = [5, 10, 20, 40];
    average_first(&gold, 2) == Some(7)
    average_first(&gold, 4) == Some(18)
    average_first(&gold, 0) == None
    average_first(&gold, 9) == None
```

## Hints

- "call to unsafe function" means that the call has to be in `unsafe { ... }`.
- `if n == 0 { return None; }`
- `sum_first(v, n).map(|sum| sum / n as u32)`

## Solution

```diff
+/// # Safety
+/// `n` must not be bigger than `v.len()`.
 pub unsafe fn sum_first_unchecked(v: &[u32], n: usize) -> u32 {
@@
 pub fn sum_first(v: &[u32], n: usize) -> Option<u32> {
     if n > v.len() {
         return None;
     }
-    Some(sum_first_unchecked(v, n))
+    // SAFETY: n is not bigger than v.len(), see above.
+    Some(unsafe { sum_first_unchecked(v, n) })
@@
 pub fn average_first(v: &[u32], n: usize) -> Option<u32> {
-    todo!()
+    if n == 0 {
+        return None;
+    }
+    sum_first(v, n).map(|sum| sum / n as u32)
```

## Quiz

What is undefined behavior?

- [ ] a panic
- [ ] an error from the compiler
- [x] the program can do anything, and maybe it even looks fine
- [ ] an error message while it runs

The compiler **believes** that you keep the contract, and uses this to make your code faster. If you break it, the result can be anything.
