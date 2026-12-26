---
skill: Collecting less | Each `collect` in the middle builds a list for nothing.
uses: scales.rs tally.rs
golden: with .any
---
# Collect Less

> The workers take the barrels from the ship and put them on the ground. Then they load them onto a cart. Then they put them on the ground again. This takes all day.

An iterator works with one item at a time, so it needs no list. But each `collect` in the middle makes a new `Vec` with all items, only to read them again.

```rust
let levels = [3, 12, 40, 7];
let sum: u32 = levels.iter().filter(|level| **level > 5).map(|level| level * 2).sum();
let anybody = levels.iter().any(|level| *level == 40);
println!("{sum} {anybody}");
```

- Write **one** chain. Call `collect` only at the end, and only if you need a list.
- `any`, `all`, `find` and `position` stop when the answer is clear.

In a release build, such a chain is as fast as a loop that you write by hand.

If big and small letters should be equal, use `eq_ignore_ascii_case`. It compares two texts without a copy. `to_lowercase()` makes a new `String` for every name.

## Task

Rewrite both functions, so that they need no allocation. The results stay the same.

## Checks

```checks
use tally::count;

fn crowd(size: u32) -> Vec<Hero> {
    let name = |n| if n == size / 2 { "FERRIS" } else { "Somebody" };
    (0..size).map(|n| Hero { name: name(n), level: n % 20, gold: n }).collect()
}

still_right
    gold_of_the_strong(&crowd(40)) == 490
    has_a_legend(&crowd(40))
    !has_a_legend(&crowd(40)[..10])
    (gold_of_the_strong(&[]), has_a_legend(&[])) == (0, false)

gold_without_allocations
    let heroes = crowd(1000);
    let (_, stops) = count(|| gold_of_the_strong(&heroes));
    println!("{stops} allocations for the gold. You don't need any.");
    stops == 0

legend_without_allocations
    let heroes = crowd(1000);
    let (found, stops) = count(|| has_a_legend(&heroes));
    println!("{stops} allocations for the legend. You don't need any.");
    found
    stops == 0
```

## Hints

- `heroes.iter().filter(|hero| hero.level >= 10).map(|hero| hero.gold).sum()`
- `heroes.iter().any(|hero| ...)`
- `hero.name.eq_ignore_ascii_case("ferris")`

## Solution

```diff
 fn gold_of_the_strong(heroes: &[Hero]) -> u32 {
-    let strong: Vec<&Hero> = heroes.iter().filter(|hero| hero.level >= 10).collect();
-    let gold: Vec<u32> = strong.iter().map(|hero| hero.gold).collect();
-    gold.iter().sum()
+    heroes.iter().filter(|hero| hero.level >= 10).map(|hero| hero.gold).sum()
@@
 fn has_a_legend(heroes: &[Hero]) -> bool {
-    let names: Vec<String> = heroes.iter().map(|hero| hero.name.to_lowercase()).collect();
-    names.contains(&"ferris".to_string())
+    heroes.iter().any(|hero| hero.name.eq_ignore_ascii_case("ferris"))
```

## Quiz

A million heroes, and the third one is called Ferris. How many does `iter().any(...)` look at?

- [ ] all of them
- [x] three
- [ ] half of them
- [ ] none, it's lazy

`any` stops at the first match. The version with `collect` makes a million copies first, and then it looks at three of them.
