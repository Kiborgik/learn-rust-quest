---
skill: Callbacks for C | `extern "C" fn` is a function that C can call.
must: qsort
---
# C Calls You Back

> An old machine can sort everything. But again and again it stops and asks you: "Which of these two comes first?"

Some C functions take a function from you and call it. `qsort` can sort anything, but you have to compare two items for it:

```rust
use std::ffi::{c_int, c_void};

unsafe extern "C" {
    fn qsort(base: *mut c_void, count: usize, size: usize, compare: extern "C" fn(*const c_void, *const c_void) -> c_int);
}

extern "C" fn small_first(a: *const c_void, b: *const c_void) -> c_int {
    // SAFETY: qsort calls this only with pointers into our u8 array.
    let (a, b) = unsafe { (*a.cast::<u8>(), *b.cast::<u8>()) };
    a.cmp(&b) as c_int
}
# fn main() {
let mut bytes = [9_u8, 3, 7];
// SAFETY: the address, the count and the size belong to the same array.
unsafe { qsort(bytes.as_mut_ptr().cast(), bytes.len(), 1, small_first) };
println!("{bytes:?}");
# }
```

- With `extern "C" fn` you write a function that C can call.
- A `*const c_void` is a pointer to a value of any type. You know the type, so change it back with `cast`.
- `cmp` returns Less, Equal or Greater. As numbers they are -1, 0 and 1. This is what C needs.

A panic can't go through C code. If your function panics, Rust stops the whole program.

## Task

1. `desc` should put the biggest number first.
2. `sort_heroes` sorts by level, the lowest first. If the level is the same, it sorts by id. Use `qsort` with your own compare function.

## Checks

```checks
numbers
    let mut v = [3, -9, 12, 0, 7, 7];
    sort_desc(&mut v);
    v == [12, 7, 7, 3, 0, -9]

heroes
    let h = |id, level| Hero { id, level };
    let mut party = [h(4, 30), h(2, 12), h(9, 12), h(1, 50), h(3, 1)];
    sort_heroes(&mut party);
    party == [h(3, 1), h(2, 12), h(9, 12), h(4, 30), h(1, 50)]
```

## Hints

- Like in the example, but with `i32`, and `b.cmp(&a)`.
- `let (a, b) = unsafe { (*a.cast::<Hero>(), *b.cast::<Hero>()) };`
- Compare two tuples: `(a.level, a.id).cmp(&(b.level, b.id)) as c_int`. The size is `size_of::<Hero>()`.

## Solution

```diff
 extern "C" fn desc(a: *const c_void, b: *const c_void) -> c_int {
-    0
+    // SAFETY: qsort calls this only with pointers into our i32 slice.
+    let (a, b) = unsafe { (*a.cast::<i32>(), *b.cast::<i32>()) };
+    b.cmp(&a) as c_int
 }

+extern "C" fn by_level(a: *const c_void, b: *const c_void) -> c_int {
+    // SAFETY: qsort calls this only with pointers into our slice of heroes.
+    let (a, b) = unsafe { (*a.cast::<Hero>(), *b.cast::<Hero>()) };
+    (a.level, a.id).cmp(&(b.level, b.id)) as c_int
+}
+
@@
 pub fn sort_heroes(heroes: &mut [Hero]) {
-    todo!()
+    // SAFETY: the address, the count and the size belong to the same slice.
+    unsafe { qsort(heroes.as_mut_ptr().cast(), heroes.len(), size_of::<Hero>(), by_level) }
```

## Quiz

C calls your Rust function, and it panics. What happens?

- [ ] C catches it
- [ ] the panic goes through the C code
- [x] the whole program is stopped
- [ ] the function returns 0

C doesn't know panics, so it can't clean up its memory. The only safe thing is to stop the program.
