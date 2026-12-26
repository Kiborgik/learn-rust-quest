---
skill: Raw pointers | `unsafe` allows a few more things and checks nothing for you.
must: unsafe
---
# Two Halves of One List

> You are in the deepest cellar of Rust. Here you can do things that the compiler can't check. So you have to check them yourself.

`unsafe` doesn't switch off the borrow checker. It only allows a few more things, and you promise to use them in the right way. The most important one: you can read and write through a **raw pointer**.

```rust
let mut numbers = [1, 2, 3];
let pointer = numbers.as_mut_ptr();
// SAFETY: index 2 is in the array, and there is no other reference to it.
unsafe {
    *pointer.add(2) = 30;
}
println!("{numbers:?}");
```

`*const T` and `*mut T` are like pointers in C. They have no lifetime. They can be null, or they can point to freed memory. You can **make** such a pointer in safe code. But you can only **use** it in `unsafe`. For a single value, write `&raw mut hp`. `slice::from_raw_parts_mut(pointer, len)` makes a slice from a pointer.

Why do we need this? Some code is correct, but the compiler can't see it. Two `&mut` to different halves of a slice are fine. But the compiler only sees two `&mut` to the same slice.

So the standard library uses `unsafe` once, inside of a **safe** function, and everybody can call it.

One rule: above each `unsafe`, write `// SAFETY:` and the reason why this is correct. If you don't know the reason, don't use `unsafe`.

## Task

1. `split_at_mut` returns both halves of a slice, but it doesn't compile. Use a raw pointer.
2. `first_two_mut` returns the first two items, or `None` if there are fewer than two. Use your `split_at_mut`. You don't need `unsafe` here.

## Checks

```checks
splitting
    let mut v = [1, 2, 3, 4, 5];
    let (a, b) = split_at_mut(&mut v, 2);
    (&*a, &*b) == (&[1, 2][..], &[3, 4, 5][..])
    a[0] = 10;
    b[0] = 30;
    v == [10, 2, 30, 4, 5]
    let (a, b) = split_at_mut(&mut v, 5);
    (a.len(), b.len()) == (5, 0)

#[should_panic]
past_the_end
    split_at_mut(&mut [1, 2], 3);

first_two
    let mut v = [1, 2, 3];
    if let Some((a, b)) = first_two_mut(&mut v) {
        std::mem::swap(a, b);
    }
    v == [2, 1, 3]
    first_two_mut(&mut [7]).is_none()
```

## Hints

- `let start = values.as_mut_ptr();`
- `unsafe { (slice::from_raw_parts_mut(start, mid), slice::from_raw_parts_mut(start.add(mid), len - mid)) }`
- `if values.len() < 2 { return None; } let (a, b) = split_at_mut(values, 1); Some((&mut a[0], &mut b[0]))`

## Solution

```diff
 pub fn split_at_mut(values: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
     let len = values.len();
     assert!(mid <= len, "mid {mid} is past the end ({len})");
-    (&mut values[..mid], &mut values[mid..])
+    let start = values.as_mut_ptr();
+    // SAFETY: both parts are in the slice, and they have no item in common.
+    unsafe { (slice::from_raw_parts_mut(start, mid), slice::from_raw_parts_mut(start.add(mid), len - mid)) }
@@
 pub fn first_two_mut(values: &mut [i32]) -> Option<(&mut i32, &mut i32)> {
-    todo!()
+    if values.len() < 2 {
+        return None;
+    }
+    let (first, rest) = split_at_mut(values, 1);
+    Some((&mut first[0], &mut rest[0]))
```

## Quiz

What does an `unsafe` block switch off?

- [ ] the borrow checker
- [x] nothing, it only allows a few more things
- [ ] all checks of types
- [ ] the checks for indexes

In an `unsafe` block, `values[99]` still panics, and you still can't use a moved value. You can only do a few more things, and you have to check them yourself.
