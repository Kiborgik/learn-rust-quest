---
skill: Calling C | A C text ends with a 0 byte. `CString` adds it.
must: abs, strlen
---
# Calling C

> The oldest scrolls are written in C. They still work, and you can use them from Rust.

Rust can call C functions. First you write down how they look:

```rust
use std::ffi::{CString, c_char, c_int};

unsafe extern "C" {
    fn abs(x: c_int) -> c_int;
    fn puts(text: *const c_char) -> c_int;
}
# fn main() {
// SAFETY: abs works for every number except i32::MIN.
println!("{}", unsafe { abs(-7) });

let text = CString::new("hello from C").unwrap();
// SAFETY: text ends with a 0, and it is alive during the call.
unsafe { puts(text.as_ptr()) };
# }
```

- `unsafe extern`: you promise that these lines are right. The compiler can't check them.
- In C, a text ends with a **0 byte**. `CString::new` adds it. If there is already a 0 byte in the text, you get an error.

Be careful with `CString::new(text).unwrap().as_ptr()` in one line. Rust drops the `CString` at the end of the line, and then the pointer points to freed memory. So keep the `CString` in a variable.

## Task

1. The `extern` block uses the old style. Fix it.
2. `c_abs` is a safe function that calls `abs`. In C, `abs` doesn't work for `i32::MIN`. So return `None` for this number.
3. `c_strlen` is a safe function that calls `strlen`. If there is a 0 byte in the text, return `None`.

## Checks

```checks
absolute
    c_abs(-42) == Some(42)
    c_abs(7) == Some(7)
    c_abs(i32::MIN) == None

lengths
    c_strlen("hello") == Some(5)
    c_strlen("") == Some(0)
    assert_eq!(c_strlen("crab 🦀"), Some(9), "strlen counts bytes");
    c_strlen("bad\0text") == None
```

## Hints

- Since edition 2024, you write `unsafe extern "C" { ... }`.
- `if x == i32::MIN { return None; }` and then `Some(unsafe { abs(x) })`
- `let text = CString::new(text).ok()?; Some(unsafe { strlen(text.as_ptr()) })`

## Solution

```diff
-extern "C" {
+unsafe extern "C" {
@@
 pub fn c_abs(x: i32) -> Option<i32> {
-    todo!()
+    if x == i32::MIN {
+        return None;
+    }
+    // SAFETY: x is not i32::MIN, see above.
+    Some(unsafe { abs(x) })
@@
 pub fn c_strlen(text: &str) -> Option<usize> {
-    todo!()
+    let text = CString::new(text).ok()?;
+    // SAFETY: text ends with a 0 byte, and it lives until the end of the function.
+    Some(unsafe { strlen(text.as_ptr()) })
```

## Quiz

You write `let p = CString::new(s).unwrap().as_ptr();` and use `p` in the next line. What is wrong?

- [ ] nothing
- [x] the `CString` is already dropped, so `p` points to freed memory
- [ ] a `CString` has no `as_ptr`
- [ ] `p` has the wrong type

A raw pointer doesn't keep a value alive. So keep the `CString` in a variable until you don't need the pointer anymore.
