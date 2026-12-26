---
skill: Option | An `Option` says that a value can be missing. There is no `null`.
golden: with .unwrap_or
---
# Maybe a Treasure

> There are many chests in the swamp. Some have gold in them, others are empty. An empty chest is not an error.

Rust has no `null`. A value that may be missing is an `Option`: either `Some(value)` or `None`.

```rust
fn find_key(room: u32) -> Option<String> {
    if room == 7 { Some(String::from("golden key")) } else { None }
}

match find_key(7) {
    Some(key) => println!("Found a {key}"),
    None => println!("Empty room"),
}
```

An `Option` is not a number. You first have to check what is inside:

```rust,compile_fail
let n: Option<u32> = Some(5);
println!("{}", n + 1);
```

`n.unwrap_or(0)` gives you the value, or 0 if there is none.

## Task

1. `find_treasure`: chest 1 holds 50, chest 2 holds 120, chest 3 holds 7. The others are empty.
2. `gold_or_nothing` returns the gold, or 0 for an empty chest.
3. `double_treasure` is like `find_treasure`, but doubles the gold.

## Checks

```checks
finding
    find_treasure(1) == Some(50)
    find_treasure(2) == Some(120)
    find_treasure(9) == None

defaults
    gold_or_nothing(1) == 50
    gold_or_nothing(9) == 0

doubling
    double_treasure(3) == Some(14)
    double_treasure(0) == None
```

## Hints

- The function promises an `Option`, so wrap the numbers: `1 => Some(50),`
- `find_treasure(chest).unwrap_or(0)`
- `match find_treasure(chest) { Some(gold) => Some(gold * 2), None => None }`

## Solution

```diff
 fn find_treasure(chest: u32) -> Option<u32> {
     match chest {
-        1 => 50,
-        2 => 120,
-        3 => 7,
+        1 => Some(50),
+        2 => Some(120),
+        3 => Some(7),
@@
 fn gold_or_nothing(chest: u32) -> u32 {
-    find_treasure(chest) + 0
+    find_treasure(chest).unwrap_or(0)
@@
 fn double_treasure(chest: u32) -> Option<u32> {
-    todo!()
+    match find_treasure(chest) {
+        Some(gold) => Some(gold * 2),
+        None => None,
+    }
```

## Quiz

`n` is `Some(5)`. Why does Rust refuse `n + 1`?

- [x] `n` could be `None`, and you have not said what to do then
- [ ] `Some(5)` is text
- [ ] `n` has to be `mut`
- [ ] you can't add to a `Some` that is so small

`Option<u32>` and `u32` are different types. So you can't forget the case where the value is missing.
