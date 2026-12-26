---
skill: Changing a list in place | `retain` keeps the items that fit and removes the rest.
uses: fish.rs
ban: for * in, while, loop
golden: without for
---
# Throw Back the Small Ones

> Your boat is full of fish. The big fish are for the king. The small fish go back into the river.

An iterator makes a **new** list. Often you want to change the list that you have. These methods do that, and they take a closure, too:

```rust
let mut coins = vec![5, 1, 9, 9, 2];
coins.retain(|coin| *coin > 1);
println!("{coins:?}");
let big: Vec<u32> = coins.extract_if(.., |coin| *coin > 5).collect();
println!("{big:?} {coins:?}");
```

```output
[5, 9, 9, 2]
[9, 9] [5, 2]
```

| Method | Does |
|---|---|
| `retain(f)` | keeps the items where `f` is `true`, and removes all others |
| `extract_if(.., f)` | removes the items where `f` is `true`, and gives them to you |
| `sort_by_key(f)` | sorts by the value that `f` returns, the smallest first |

The `..` means the whole list. `extract_if` is lazy, like every iterator: without the `collect`, nothing happens.

## Task

No loops.

1. `throw_back` removes all fish that are lighter than `smallest`. It has a bug: it misses some fish, and then it panics.
2. `for_the_king` removes every fish with a weight of 5 or more, and returns these fish.
3. `line_up` puts the lightest fish first.

## Checks

```checks
fn boat(weights: &[u32]) -> Vec<Fish> {
    weights.iter().map(|weight| Fish { name: "fish", weight: *weight }).collect()
}

the_small_ones
    let mut full = boat(&[3, 1, 1, 8, 5, 1]);
    throw_back(&mut full, 2);
    full == boat(&[3, 8, 5])
    throw_back(&mut full, 100);
    full.is_empty()

the_big_ones
    let mut full = boat(&[3, 8, 1, 5]);
    for_the_king(&mut full) == boat(&[8, 5])
    full == boat(&[3, 1])
    for_the_king(&mut full).is_empty()

sorted_by_weight
    let mut full = catch();
    line_up(&mut full);
    (full[0].name, full[3].name) == ("Minnow", "Pike")
```

## Hints

- In `retain` you say which items **stay**.
- `catch.retain(|fish| fish.weight >= smallest);`
- `catch.extract_if(.., |fish| fish.weight >= 5).collect()`
- `catch.sort_by_key(|fish| fish.weight);`

## Solution

```diff
 fn throw_back(catch: &mut Vec<Fish>, smallest: u32) {
-    for i in 0..catch.len() {
-        if catch[i].weight < smallest {
-            catch.remove(i);
-        }
-    }
+    catch.retain(|fish| fish.weight >= smallest);
@@
 fn for_the_king(catch: &mut Vec<Fish>) -> Vec<Fish> {
-    todo!()
+    catch.extract_if(.., |fish| fish.weight >= 5).collect()
@@
 fn line_up(catch: &mut [Fish]) {
-    todo!()
+    catch.sort_by_key(|fish| fish.weight);
```

## Quiz

What happens in this loop, if `v` is `[0, 0, 7]`?

```rust,should_panic
let mut v = vec![0, 0, 7];
for i in 0..v.len() {
    if v[i] == 0 {
        v.remove(i);
    }
}
```

- [ ] both zeros go, and 7 is left
- [x] the second zero is skipped, and then it panics
- [ ] it doesn't compile
- [ ] it never ends

After a `remove`, all items behind it move one position forward. So the loop misses the next item, and at the end `i` is too big. `retain` doesn't have this problem.
