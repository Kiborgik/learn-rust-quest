---
skill: One writer | Many can read a value at once, or one can write.
ban: .clone()
---
# The One-Writer Rule

> The bridge has a law: many people may read a scroll at the same time, or one person may write on it. Three students broke the law.

To change something you borrowed, borrow it with `&mut`:

```rust
fn heal(hp: &mut u32) {
    *hp += 10;
}

let mut hp = 50;
heal(&mut hp);
println!("{hp}");
```

`*hp` means "the value behind `hp`". The owner has to be `mut` too.

| While this is in use | Others may |
|---|---|
| `&x` | read `x` |
| `&mut x` | do nothing with `x` |

So: **many readers or one writer**. A borrow ends at its **last use**. So this is fine:

```rust
let mut sword = String::from("Sword");
let first = &mut sword;
first.push_str("!");
let second = &mut sword;
second.push_str("?");
println!("{sword}");
```

## Task

Each function breaks the law once. Change a type or move a line. No `.clone()`.

## Checks

```checks
gold
    let mut purse = 10;
    add_gold(&mut purse, 5);
    add_gold(&mut purse, 20);
    purse == 35

forging
    forge() == "Blade +1 +2"

polishing
    polish() == 13
```

## Hints

- `add_gold` wants to change the purse, so it needs a `&mut u32`.
- In `forge`, two writers are active at the same time. Finish with `first` before you create `second`.
- In `polish`, the `println!` still reads `before` after the change. Move the `println!` above `push_str`.

## Solution

```diff
-fn add_gold(purse: &u32, amount: u32) {
+fn add_gold(purse: &mut u32, amount: u32) {
@@
 fn forge() -> String {
     let mut blade = String::from("Blade");
     let first = &mut blade;
-    let second = &mut blade;
     first.push_str(" +1");
+    let second = &mut blade;
@@
 fn polish() -> usize {
     let mut armor = String::from("Armor");
     let before = &armor;
-    armor.push_str(" (shiny)");
     println!("Before polishing: {before}");
+    armor.push_str(" (shiny)");
```

## Quiz

Does this compile?

```rust
let mut s = String::from("a");
let r1 = &s;
let r2 = &s;
println!("{r1}{r2}");
let r3 = &mut s;
r3.push_str("b");
```

- [ ] no, `r1` and `r2` can't exist at the same time
- [ ] no, `r3` can't exist next to `r1`
- [x] yes
- [ ] no, `s` can't be `mut` here

Two readers at the same time are fine. The `println!` is the last line that uses them. After it, a writer is allowed.
