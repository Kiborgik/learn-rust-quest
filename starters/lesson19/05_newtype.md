---
skill: The orphan rule | The trait or the type has to be yours.
---
# The Orphan Rule

> You can't change the flag of the king. But you can make your own flag and put his flag on it.

You can write `impl Trait for Type` only if the trait or the type is **yours**. This is called the **orphan rule**. `Display` and `Vec` both belong to the standard library, so this doesn't compile:

```rust,compile_fail
use std::fmt;

impl fmt::Display for Vec<String> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.join(", "))
    }
}
```

Otherwise two libraries could write the same `impl`, and Rust wouldn't know which one to use.

The solution is a struct with one field. It is **your** type, and it doesn't make the program slower:

```rust
use std::fmt;
use std::ops::Deref;

struct Roster(Vec<String>);

impl fmt::Display for Roster {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.0.join(", "))
    }
}

impl Deref for Roster {
    type Target = Vec<String>;

    fn deref(&self) -> &Vec<String> {
        &self.0
    }
}

let team = Roster(vec!["Lumi".into(), "Corro".into()]);
println!("{team} ({} people)", team.len());
```

With `Deref` it still has all methods of a `Vec`.

## Task

Make a type `Inventory` around `Vec<Item>`. Give it `Display` and `Deref`.

## Checks

```checks
fn inv() -> Inventory {
    Inventory(vec![Item { name: "rope".into(), qty: 2 }, Item { name: "torch".into(), qty: 1 }])
}

display
    inv().to_string() == "[rope x2, torch x1]"
    Inventory(vec![]).to_string() == "[]"

deref
    let i = inv();
    i.len() == 2
    i[1].name == "torch"
    i.iter().map(|x| x.qty).sum::<u32>() == 3
```

## Hints

- `struct Inventory(Vec<Item>);`
- Change the `impl` to `impl fmt::Display for Inventory`, and use `self.0.iter()`.
- `main` makes a `Vec`. Put it into your type there, too: `Inventory(vec![...])`

## Solution

```diff
 struct Item {
     name: String,
     qty: u32,
 }

-impl fmt::Display for Vec<Item> {
+struct Inventory(Vec<Item>);
+
+impl Deref for Inventory {
+    type Target = Vec<Item>;
+
+    fn deref(&self) -> &Vec<Item> {
+        &self.0
+    }
+}
+
+impl fmt::Display for Inventory {
     fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
-        let parts: Vec<String> = self.iter().map(|i| format!("{} x{}", i.name, i.qty)).collect();
+        let parts: Vec<String> = self.0.iter().map(|i| format!("{} x{}", i.name, i.qty)).collect();
@@
 fn main() {
-    let inv = vec![Item { name: "rope".into(), qty: 2 }];
+    let inv = Inventory(vec![Item { name: "rope".into(), qty: 2 }]);
```

## Quiz

Which one is allowed in your program?

- [ ] `impl Display for Vec<u8>`
- [x] `impl MyTrait for Vec<u8>`
- [ ] `impl Iterator for String`
- [ ] `impl Clone for std::fs::File`

`MyTrait` is yours, so you can write it for any type.
