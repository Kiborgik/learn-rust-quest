---
skill: Backtraces | `#[track_caller]` shows the line that called your helper.
uses: mimics.rs
---
# Where Did It Panic?

> "Somebody died in room 12," says the guard. But room 12 is his own office. He always writes down the room where he **heard** about it.

A panic shows you the line where it happened. With `RUST_BACKTRACE=1`, it also shows the functions that were called before. Read this list from the top, and look for the first line in **your** code.

If you write a helper function for your tests, the panic shows a line in the helper. This doesn't help you. With `#[track_caller]`, it shows the line of the **caller**:

```rust
#[track_caller]
fn assert_even(n: u32) {
    assert!(n % 2 == 0, "{n} is odd");
}

assert_even(4);
```

Also be careful with `f64`: `0.1 + 0.2 == 0.3` is **false**, because a computer can't store 0.1 exactly. So don't compare `f64` values with `==`. Check if they are close:

```rust
let sum: f64 = 0.1 + 0.2;
println!("{sum} {} {}", sum == 0.3, (sum - 0.3).abs() < 0.001);
```

```output
0.30000000000000004 false true
```

## Task

1. A panic in `assert_alive` should show the line of the caller.
2. `assert_close` passes if the difference of both numbers is less than 0.001. If not, it panics with a message that shows both numbers. This panic should also show the line of the caller.

## Checks

```checks
use mimics::{confession, is_caught};

the_panic_shows_the_caller
    let line = line!() + 1;
    let found = confession(|| assert_alive("Bob", 0)).expect("Bob is dead");
    (found.line, found.message.as_str()) == (line, "Bob is dead")

close_enough
    !is_caught(|| assert_close(0.1 + 0.2, 0.3))
    !is_caught(|| assert_close(100.0, 100.0004))
    !is_caught(|| assert_close(-2.0, -2.0004))

too_far
    is_caught(|| assert_close(1.0, 1.01))
    is_caught(|| assert_close(1.01, 1.0))

the_message_shows_the_numbers
    let line = line!() + 1;
    let found = confession(|| assert_close(1.0, 1.5)).expect("that is not close");
    found.line == line
    found.message.contains("1.5")
```

## Hints

- `#[track_caller]` above both functions.
- `(a - b).abs() < 0.001`
- `assert!((a - b).abs() < 0.001, "{a} is not close to {b}");`

## Solution

```diff
 mod mimics;

+#[track_caller]
@@
 pub fn assert_alive(name: &str, hp: i32) {
     assert!(hp > 0, "{name} is dead");
 }

+#[track_caller]
 pub fn assert_close(a: f64, b: f64) {
-    assert_eq!(a, b);
+    assert!((a - b).abs() < 0.001, "{a} is not close to {b}");
```

## Quiz

What does `#[track_caller]` do?

- [ ] it prints all functions that were called
- [x] a panic shows the line where the function was called
- [ ] it makes the function faster
- [ ] it catches the panic

`unwrap` has it, too. So you see the line with your `unwrap`, and not a line in the standard library.
