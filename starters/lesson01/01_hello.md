---
skill: Printing | `println!` fills each `{}` with the next value.
---
# Wake up, Ferris

> Ferris the crab wakes up in a strange village. Time to say hello.

Every program starts in `main`. `println!` prints one line.

```rust
fn main() {
    println!("I am {} years old", 3);
    println!("{} and {}", "salt", "pepper");
}
```

```output
I am 3 years old
salt and pepper
```

- The `!` says that `println!` is a **macro**, not a normal function.
- `{}` is a gap. The values after the text fill the gaps in order.
- A statement ends with `;`.

## Task

Print exactly these two lines. In the second one, pass `10` through a `{}`.

```output
Hello, Rustacean!
Ferris has 10 legs.
```

## Hints

- Read the compiler error. It names the one missing character.
- Macros need a `!`: `println!("...")`.
- The second line is `println!("Ferris has {} legs.", 10);`

## Solution

```diff
 fn main() {
-    println("Hello, Rustacean!");
+    println!("Hello, Rustacean!");
+    println!("Ferris has {} legs.", 10);
```

## Quiz

What does this print?

```rust
println!("{} + {} = {}", 2, 2, 2 + 2);
```

- [ ] `{} + {} = {}`
- [x] `2 + 2 = 4`
- [ ] `2 2 4`
- [ ] nothing, it doesn't compile

Each `{}` takes the next value. Rust calculates `2 + 2` first, so the last gap gets 4.
