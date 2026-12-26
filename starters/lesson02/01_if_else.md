---
skill: If as a value | `if` gives a value back. Both branches need the same type.
golden: without mut
---
# Fork in the Tunnel

> Outside the village you find a cave. The tunnel splits in two. You have to decide.

```rust
let hp = 30;
if hp < 50 {
    println!("Low health!");
} else if hp < 80 {
    println!("Scratched.");
} else {
    println!("Fresh as a crab.");
}
```

- No `( )` around the condition, but the `{ }` are required.
- The condition has to be a `bool`. A number is not a yes or no, so `if 1 { }` is an error.
- Join conditions with `&&` (and), `||` (or) and `!` (not).

An `if` also gives a value back, so you can put it after `let`:

```rust
let hp = 30;
let label = if hp < 50 { "weak" } else { "strong" };
println!("{label}");
```

Both branches need the same type, because a variable can only have one type.

## Task

Fix the two broken decisions. The other tunnel is called "the dark tunnel".

```output
The tunnel is lit.
You take the dark tunnel.
Ferris feels nervous.
```

## Hints

- `torches` is a number, not a `bool`. Compare it with something: `torches > 0`.
- The first branch gives text, so the `else` branch has to give text too.
- `else { "the dark tunnel" }`

## Solution

```diff
 fn main() {
     let torches = 3;
     let gold = 80;
     let danger = 7;

-    if torches {
+    if torches > 0 {
@@ fn main
-    let path = if gold > 100 { "the golden tunnel" } else { 0 };
+    let path = if gold > 100 { "the golden tunnel" } else { "the dark tunnel" };
```

## Quiz

In many languages `if torches { }` works for a number. Why not in Rust?

- [x] a condition has to be a `bool`, so you write down what you mean
- [ ] `torches` would have to be `mut`
- [ ] numbers can't be compared
- [ ] `if` needs `( )` around numbers

`if torches` could mean "not zero" or "above zero". For -1 that is a difference. In Rust you write what you mean: `torches > 0`.
