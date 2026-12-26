---
skill: Vec | `v.get(7)` gives an `Option`. `v[7]` panics if nothing is there.
---
# The Backpack

> Behind the swamp is a big market. Before you buy things, you need a backpack.

An array has a fixed length. A `Vec` is a list that can grow and shrink. All its items have the same type.

```rust
let mut bag = Vec::new();
bag.push("rope");
bag.push("map");
let last = bag.pop();
println!("{bag:?}, took out {last:?}");
```

- `vec![1, 2, 3]` makes a list with items in it.
- `pop` gives an `Option`, because the list can be empty. `unwrap()` takes the value out, and panics if there is none.
- `bag[7]` **panics** when there is no item 7. `bag.get(7)` gives `None`.
- `bag.remove(7)` removes an item. It panics too, if there is no item 7. `bag.try_remove(7)` gives `None`.
- Also useful: `len`, `insert(0, x)`, `contains(&x)`, `is_empty`.

## Task

Make it print:

```output
Backpack: ["rope", "torch", "map"]
Dropped: map
Slot 5: empty
Items left: 2
```

## Hints

- `push` changes the backpack, so it has to be `mut`.
- `pop` gives an `Option`. Here you know that the bag isn't empty: `backpack.pop().unwrap()`
- `backpack[5]` gives no `Option`, it panics. Use `match backpack.get(5)`.
- `get` gives a reference to the item: `Some(item) => *item,`

## Solution

```diff
 fn main() {
-    let backpack = Vec::new();
+    let mut backpack = Vec::new();
@@ fn main
-    let dropped = backpack.pop();
+    let dropped = backpack.pop().unwrap();
     println!("Dropped: {dropped}");

-    let slot5 = match backpack[5] {
-        Some(item) => item,
+    let slot5 = match backpack.get(5) {
+        Some(item) => *item,
```

## Quiz

What does this print?

```rust
let mut v = vec![10, 20, 30];
v.remove(0);
v.push(40);
println!("{:?} {:?}", v.get(2), v.get(3));
```

- [x] `Some(40) None`
- [ ] `Some(30) Some(40)`
- [ ] `Some(30) None`
- [ ] nothing, it panics

After `remove` and `push` the list is 20, 30, 40. Position 2 holds 40, and position 3 doesn't exist.
