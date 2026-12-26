---
skill: Recursive macros | A macro that calls itself needs a rule for the end.
---
# Echoes

> A macro can call itself. Each time it gets a shorter list, until the list is empty.

Each call takes one item from the list. A rule for the empty list ends it:

```rust
macro_rules! backwards {
    () => {
        String::new()
    };
    ($first:ident $($rest:ident)*) => {
        backwards!($($rest)*) + stringify!($first) + " "
    };
}

println!("{}", backwards!(one two three));
```

```output
three two one 
```

- `$x:tt` takes any one token. `$($rest:tt)*` takes all other tokens.
- The result is normal code. So you can also use it in a `const`.
- After 128 calls the compiler stops with an error. For long lists, use a repetition.

Some macros have a helper rule that is only for the macro itself. Usually it starts with an `@`: `(@step $sum:expr) => { ... };`

## Task

1. `count!` counts one too many.
2. `sum!` adds any number of values. `sum!()` is 0. Let it call itself.

## Checks

```checks
counting
    count!() == 0
    count!(x) == 1
    PARTY_SIZE == 3

summing
    let empty: i32 = sum!();
    empty == 0
    sum!(5) == 5
    sum!(1, 2, 3) == 6
    sum!(10, -4, 2 * 3) == 12
```

## Hints

- How many things are in an empty list?
- `() => { 0 };`
- `($x:expr $(, $rest:expr)*) => { $x + sum!($($rest),*) };`

## Solution

```diff
@@ macro_rules! count
     () => {
-        1usize
+        0usize
@@
 macro_rules! sum {
-    ($($t:tt)*) => {
+    () => {
         0
     };
+    ($x:expr $(, $rest:expr)*) => {
+        $x + sum!($($rest),*)
+    };
```

## Quiz

What ends a macro that calls itself?

- [ ] a `return`
- [x] a rule for the smallest input that doesn't call it again
- [ ] the borrow checker
- [ ] it stops after three rounds

It is the same with a function that calls itself: there has to be an end. Without it, the compiler stops after 128 calls.
