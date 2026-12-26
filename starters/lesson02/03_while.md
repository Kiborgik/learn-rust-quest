---
skill: While loops | `while` checks its condition before every round.
---
# Torchlight Countdown

> Your torch will go out soon. Count the last seconds of light.

`while` checks its condition before every round:

```rust
let mut stamina = 3;
while stamina > 0 {
    println!("Running! ({stamina})");
    stamina -= 1;
}
```

It prints 3, 2, 1 and stops. There is no `i--` in Rust. Write `i -= 1`.

## Task

Five seconds of light are left:

```output
5...
4...
3...
2...
1...
Darkness!
```

## Hints

- `torch` changes inside the loop, so it has to be `mut`.
- It builds, but there is one line too many. Look at the condition.
- `while torch > 0 {`

## Solution

```diff
 fn main() {
-    let torch = 5;
+    let mut torch = 5;

-    while torch >= 0 {
+    while torch > 0 {
```

## Quiz

How many times does this print "tick"?

```rust
let mut n = 10;
while n > 1 {
    println!("tick");
    n /= 2;
}
```

- [ ] 5
- [ ] 4
- [x] 3
- [ ] 2

`n` is 10, 5, 2, 1. The loop runs for 10, 5 and 2. With whole numbers, 5 / 2 is 2.
