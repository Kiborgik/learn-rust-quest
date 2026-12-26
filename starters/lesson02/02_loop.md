---
skill: Loops with a result | `break` can bring a value out of a `loop`.
---
# The Endless Echo

> Ferris shouts into a deep cave. Every echo is twice as loud as the one before.

`loop` repeats until a `break`. The value after `break` is the result of the whole loop:

```rust
let mut tries = 0;
let prize = loop {
    tries += 1;
    if tries == 4 {
        break tries * 10;
    }
};
println!("{prize}");
```

This prints 40. A `break;` without a value gives `()`, which means "nothing". You can't print that.

## Task

Stop when the echo is above 100, and store that echo in `loudest`.

```output
After 7 shouts the echo reached 128.
```

## Hints

- `loudest` is `()`, because `break;` has no value.
- Give the value to break: `break echo;`

## Solution

```diff
@@ fn main
         if echo > 100 {
-            break;
+            break echo;
```

## Quiz

What does this print?

```rust
let mut i = 0;
let v = loop {
    i += 3;
    if i > 10 {
        break i - 1;
    }
};
println!("{v}");
```

- [x] `11`
- [ ] `12`
- [ ] `10`
- [ ] `9`

`i` is 3, 6, 9, 12. At 12 the loop ends, and its result is 12 - 1.
