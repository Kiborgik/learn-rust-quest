---
skill: Ownership | Every value has one owner. `let b = a;` moves it.
ban: .clone()
---
# Hand-Me-Down Sword

> At the Bridge of Ownership, every item has exactly one owner. Your father gives you his sword. Now it is yours, and not his anymore.

Every value in Rust has one **owner**. When the owner is gone, Rust deletes the value. So Rust needs no garbage collector.

`let b = a;` **moves** the `String` to a new owner. After that, you can't use `a` anymore:

```rust,compile_fail
let a = String::from("Excalibur");
let b = a;
println!("{a}");
```

A function call moves the value, too. Then the function owns it. The function can return it to you:

```rust
fn polish(sword: String) -> String {
    println!("Polishing {sword}");
    sword
}

let mine = String::from("Excalibur");
let mine = polish(mine);
println!("{mine} is back");
```

## Task

In every line, use the variable that owns the sword at that moment. `.clone()` is not allowed here.

```output
Father's sword: Rusty Blade
The smith inspects Rusty Blade.
Ferris now wields Rusty Blade.
```

## Hints

- "borrow of moved value: `sword`" means that `sword` gave its value away. Who has it after `let heirloom = sword;`?
- Print `{heirloom}` in the first line.
- `inspect` takes the sword and returns it. Store the result: `let heirloom = inspect(heirloom);`

## Solution

```diff
 fn main() {
     let sword = String::from("Rusty Blade");
     let heirloom = sword;

-    println!("Father's sword: {sword}");
+    println!("Father's sword: {heirloom}");

-    inspect(heirloom);
+    let heirloom = inspect(heirloom);
```

## Quiz

`a` is a `String`. After `let b = a;` you can't use `a` anymore. Why?

- [x] two owners would both delete the same memory
- [ ] a `String` can only be read once
- [ ] `a` was not `mut`
- [ ] copying text is not possible

One owner means that the memory is freed once. In C, a program can free the same memory twice, and that is a serious bug. In Rust, such code doesn't compile.
