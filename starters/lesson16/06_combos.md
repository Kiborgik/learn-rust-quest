---
skill: Combinations | `array_combinations` gives every pair exactly once.
crates: itertools
ban: let mut, for * in, while, loop
---
# Every Combination

> Which hats go with which cloaks? Who can fight as a pair? You need all combinations.

```rust
use itertools::Itertools;

let menu: Vec<String> = ["soup", "bread"]
    .iter()
    .cartesian_product(["ale", "tea"])
    .map(|(food, drink)| format!("{food}+{drink}"))
    .collect();
println!("{menu:?}");

let games: Vec<[i32; 2]> = (1..=3).array_combinations().collect();
println!("{games:?}");
println!("{:?}", [3, 9, 1].iter().minmax().into_option());
```

```output
["soup+ale", "soup+tea", "bread+ale", "bread+tea"]
[[1, 2], [1, 3], [2, 3]]
Some((1, 9))
```

- `cartesian_product`: every item with every item of the other list.
- `array_combinations`: every pair, but no pair twice. The type `[i32; 2]` says that two items go together.
- `minmax`: the smallest and the biggest item at once.

## Task

Write one chain of steps for each function.

1. `outfits`: "red + fur", every hat with every cloak.
2. `duos`: "A & B", every pair once.
3. `damage_range`: the lowest and the highest hit, or `None`.

## Checks

```checks
outfit_list
    outfits(&["red", "blue"], &["fur", "silk"]) == vec!["red + fur", "red + silk", "blue + fur", "blue + silk"]

duo_list
    duos(&["A", "B", "C"]) == vec!["A & B", "A & C", "B & C"]
    duos(&["solo"]).is_empty()

ranges
    damage_range(&[7, 2, 9, 4]) == Some((2, 9))
    damage_range(&[5]) == Some((5, 5))
    damage_range(&[]) == None
```

## Hints

- `hats.iter().cartesian_product(cloaks).map(|(hat, cloak)| format!("{hat} + {cloak}")).collect()`
- `party.iter().array_combinations().map(|[a, b]| format!("{a} & {b}")).collect()`
- `hits.iter().copied().minmax().into_option()`

## Solution

```diff src/lib.rs
 pub fn outfits(hats: &[&str], cloaks: &[&str]) -> Vec<String> {
-    todo!()
+    hats.iter().cartesian_product(cloaks).map(|(hat, cloak)| format!("{hat} + {cloak}")).collect()
@@
 pub fn duos(party: &[&str]) -> Vec<String> {
-    todo!()
+    party.iter().array_combinations().map(|[a, b]| format!("{a} & {b}")).collect()
@@
 pub fn damage_range(hits: &[u32]) -> Option<(u32, u32)> {
-    todo!()
+    hits.iter().copied().minmax().into_option()
```

## Quiz

Four friends, and everybody plays everybody once. How many games?

- [ ] 4
- [x] 6
- [ ] 8
- [ ] 16

1-2, 1-3, 1-4, 2-3, 2-4, 3-4. With `cartesian_product` you get 16, because everybody also plays against themselves.
