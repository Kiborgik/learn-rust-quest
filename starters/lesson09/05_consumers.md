---
skill: Ending a chain | `sum`, `find`, `any` and `fold` make one answer from many items.
uses: fish.rs
ban: for * in, while
---
# One Answer

> At the end of the river you want one answer. It can be a number, a name, or a yes.

The last step of a chain gives the result:

| End | Gives |
|---|---|
| `sum()`, `count()` | a number |
| `max()`, `min()`, `max_by_key(f)` | an `Option`, because there may be no items |
| `any(f)`, `all(f)` | `true` or `false` |
| `find(f)`, `position(f)` | the first item that fits, or its position |
| `fold(start, f)` | a result that you build step by step |

```rust
let heroes = [("Ferris", 9), ("Corro", 12)];
let best = heroes.iter().max_by_key(|(_, level)| level).map(|(name, _)| name);
let sum = heroes.iter().fold(0, |total, (_, level)| total + level);
println!("{best:?} {sum}");
```

Two more useful steps:

```rust
let numbers: Vec<u32> = ["1", "x", "3"].iter().filter_map(|s| s.parse().ok()).collect();
let letters: String = ["ab", "cd"].iter().flat_map(|word| word.chars()).collect();
println!("{numbers:?} {letters}");
```

`filter_map` keeps only the `Some`s. `flat_map` makes one iterator out of many small ones.

## Task

Write one chain of steps for each function.

1. `total_weight` of all fish.
2. `heaviest`: the name of the heaviest fish.
3. `any_over`: is there a fish above the limit?
4. `index_of`: the position of the fish with that name.
5. `valid_total`: the sum of everything in the log that is a number.
6. `product` of all numbers, with `fold`.
7. `all_chars`: all words as one text.

## Checks

```checks
weights
    total_weight(&catch()) == 17
    total_weight(&[]) == 0

heavy
    heaviest(&catch()) == Some("Pike")
    heaviest(&[]) == None

over
    any_over(&catch(), 7)
    !any_over(&catch(), 8)

indexes
    index_of(&catch(), "Carp") == Some(2)
    index_of(&catch(), "Shark") == None

valid
    valid_total(&["4", "oops", "6", "-1", "10"]) == 20

products
    product(&[2, 3, 4]) == 24
    product(&[]) == 1

chars
    all_chars(&["ab", "cd", "", "e"]) == "abcde"
```

## Hints

- `fish.iter().map(|f| f.weight).sum()` and `fish.iter().max_by_key(|f| f.weight).map(|f| f.name)`
- `fish.iter().any(|f| f.weight > limit)` and `fish.iter().position(|f| f.name == name)`
- `log.iter().filter_map(|s| s.parse::<u32>().ok()).sum()`
- `nums.iter().fold(1, |acc, x| acc * x)` and `words.iter().flat_map(|w| w.chars()).collect()`

## Solution

```diff
 fn total_weight(fish: &[Fish]) -> u32 {
-    todo!()
+    fish.iter().map(|f| f.weight).sum()
@@
 fn heaviest(fish: &[Fish]) -> Option<&'static str> {
-    todo!()
+    fish.iter().max_by_key(|f| f.weight).map(|f| f.name)
@@
 fn any_over(fish: &[Fish], limit: u32) -> bool {
-    todo!()
+    fish.iter().any(|f| f.weight > limit)
@@
 fn index_of(fish: &[Fish], name: &str) -> Option<usize> {
-    todo!()
+    fish.iter().position(|f| f.name == name)
@@
 fn valid_total(log: &[&str]) -> u32 {
-    todo!()
+    log.iter().filter_map(|s| s.parse::<u32>().ok()).sum()
@@
 fn product(nums: &[u64]) -> u64 {
-    todo!()
+    nums.iter().fold(1, |acc, x| acc * x)
@@
 fn all_chars(words: &[&str]) -> String {
-    todo!()
+    words.iter().flat_map(|w| w.chars()).collect()
```

## Quiz

What does this print?

```rust
let r = [5, 1, 4].iter().fold(String::new(), |text, n| format!("{text}{n}"));
println!("{r}");
```

- [ ] `10`
- [x] `514`
- [ ] `415`
- [ ] an empty line

`fold` starts with an empty text and adds each number at the end, in order.
