---
skill: Borrowing | With `&` you lend a value and still own it.
golden: without .clone()
---
# Borrowed, Not Stolen

> The librarian lets you read the spellbook. You only borrow it. The book still belongs to the library.

You don't want to give a value away and get it back every time. So **borrow** it with `&`:

```rust
fn length(text: &String) -> usize {
    text.len()
}

let name = String::from("Ferris");
let n = length(&name);
println!("{name} has {n} letters");
```

`&name` is a **reference**. `name` is still the owner, so you can use it afterwards. The function may read the value, but it can't change it.

Rust also makes sure that you never use a reference after its owner is gone.

## Task

1. Let `rune_count` and `is_fire_spell` borrow the spell.
2. Write `total_length(a, b)`. It borrows two `String`s and returns the sum of their lengths.

## Checks

```checks
borrow_twice
    let spell = String::from("Fireball");
    rune_count(&spell) == 8
    is_fire_spell(&spell)
    spell == "Fireball"

not_fire
    let spell = String::from("Ice Lance");
    !is_fire_spell(&spell)

total
    let a = String::from("Ice");
    let b = String::from("Bolt");
    total_length(&a, &b) == 7
    a == "Ice"
    b == "Bolt"
```

## Hints

- The calls use `&spell`. The type of the parameter has to fit: `spell: &String`
- `.len()` and `.starts_with()` work the same way with a reference.
- `fn total_length(a: &String, b: &String) -> usize { a.len() + b.len() }`

## Solution

```diff
-fn rune_count(spell: String) -> usize {
+fn rune_count(spell: &String) -> usize {
@@
-fn is_fire_spell(spell: String) -> bool {
+fn is_fire_spell(spell: &String) -> bool {
@@ fn is_fire_spell
     spell.starts_with("Fire")
 }

+fn total_length(a: &String, b: &String) -> usize {
+    a.len() + b.len()
+}
+
```

## Quiz

What does this print?

```rust
fn f(s: &String) -> usize { s.len() }

let s = String::from("crab");
let n = f(&s) + f(&s);
println!("{n} {s}");
```

- [ ] nothing, it doesn't compile
- [x] `8 crab`
- [ ] `4 crab`
- [ ] `8`

You can borrow `s` many times. In the end, `s` is still the owner.
