---
skill: How work grows | A loop in a loop gets 100 times slower with 10 times the items.
uses: runes.rs tally.rs
---
# How the Work Grows

> "Is anybody on this list twice?" asks the guard. With ten guests, this is easy. With a hundred thousand guests, you need a better plan.

If you want fast code, first ask one question: how much more work is it if the list gets **longer**?

| Items | One loop | A loop in a loop |
|---|---|---|
| 10 | 10 | 100 |
| 1,000 | 1,000 | 1,000,000 |
| 100,000 | 100,000 | 10,000,000,000 |

The first one is called O(n), and the second one is called O(n²). A loop in a loop is fine for ten items. For a hundred thousand items it is much too slow.

Sometimes you don't see the second loop. `contains` on a list is a loop, too. So `contains` in a loop is also a loop in a loop.

Often you only need another **collection**. A `HashSet` finds an item at once:

```rust
use std::collections::HashSet;

let mut seen = HashSet::new();
for guest in ["Lumi", "Corro", "Lumi"] {
    if !seen.insert(guest) {
        println!("{guest} is here twice");
    }
}
```

`insert` returns `false` if the item was there already.

## Task

Both functions return the right result, but they are too slow. `Rune` counts how often two runes are compared. Now this happens about two million times, but only 20,000 are allowed.

1. `has_twins` returns `true` if a rune is there twice.
2. `in_both` returns all runes from the left list that are also in the right list. They stay in the order of the left list.

## Checks

```checks
use tally::count;

fn row(numbers: impl IntoIterator<Item = u32>) -> Vec<Rune> {
    numbers.into_iter().map(Rune).collect()
}

still_right
    has_twins(&row([4, 9, 4]))
    !has_twins(&row([4, 9, 5]))
    !has_twins(&[])
    in_both(&row([5, 3, 9, 1]), &row([1, 9, 7])) == row([9, 1])

twins_in_a_big_crowd
    let crowd = row(0..2000);
    let (twins, looks) = count(|| has_twins(&crowd));
    println!("{looks} looks. 20000 are allowed.");
    !twins
    looks <= 20_000

two_big_crowds
    let (left, right) = (row(0..2000), row(1500..3500));
    let (both, looks) = count(|| in_both(&left, &right));
    println!("{looks} looks. 20000 are allowed.");
    both.len() == 500
    looks <= 20_000
```

## Hints

- Use `let mut seen = HashSet::new();` and only one loop.
- In one line: `!runes.iter().all(|rune| seen.insert(rune))`
- First make a set of the right side: `let right: HashSet<&Rune> = right.iter().collect();`. Then `contains` is fast.

## Solution

```diff
 mod tally;

 use runes::Rune;
+use std::collections::HashSet;

 fn has_twins(runes: &[Rune]) -> bool {
-    for (i, a) in runes.iter().enumerate() {
-        for b in &runes[i + 1..] {
-            if a == b {
-                return true;
-            }
-        }
-    }
-    false
+    let mut seen = HashSet::new();
+    !runes.iter().all(|rune| seen.insert(rune))
@@
 fn in_both(left: &[Rune], right: &[Rune]) -> Vec<Rune> {
+    let right: HashSet<&Rune> = right.iter().collect();
```

## Quiz

Your list gets 10 times as long. How much more work is a loop in a loop?

- [ ] 10 times
- [ ] 20 times
- [x] 100 times
- [ ] it stays the same

The outer loop runs ten times more often, and the inner loop is ten times longer. So it is fast with your small test and slow with real data.
