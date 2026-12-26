---
skill: Binary search | In a sorted list, every look removes half of the rest.
uses: runes.rs tally.rs
ban: binary_search, partition_point
---
# Cut It in Half

> There are a million scrolls on the shelf, sorted by number. You need number 270,000. Do you want to start at number 1?

Look at the scroll in the **middle**. If its number is too high, you don't need the right half. If it is too low, you don't need the left half. After 20 looks, only one scroll is left.

| Items | Looks |
|---|---|
| 1,000 | 10 |
| 1,000,000 | 20 |
| 1,000,000,000 | 30 |

This is called **binary search**. It only works if the list is **sorted**. You can check this with `list.is_sorted()`.

Use two variables, `low` and `high`. The item that you look for is always in the range `low..high`. If this range is empty, the item isn't in the list.

For the middle, use `low.midpoint(high)`. With `(low + high) / 2`, the sum can be too big for the type.

To compare, use `a.cmp(&b)`. It returns `Ordering::Less`, `Equal` or `Greater`.

The standard library has this already: `list.binary_search(&wanted)`. And `partition_point` returns the first place where the condition is false:

```rust
let levels = [1, 4, 4, 9, 12];
println!("{:?} {:?}", levels.binary_search(&9), levels.binary_search(&5));
println!("{}", levels.partition_point(|level| *level < 5));
```

```output
Ok(3) Err(3)
3
```

`Err(3)` means: 5 isn't in the list, but its place would be 3.

## Task

Write it yourself, to see how it works. `find` returns the place of `wanted` in the sorted list, or `None`. For a million items, it may compare 50 times at most. `binary_search` and `partition_point` are forbidden here.

## Checks

```checks
use tally::count;

fn numbers(count: u32) -> Vec<Rune> {
    (0..count).map(|n| Rune(n * 3)).collect()
}

small_lists
    let sorted = numbers(5);
    let places: Vec<Option<usize>> = (0..15).map(|n| find(&sorted, Rune(n))).collect();
    places.iter().flatten().count() == 5
    (places[0], places[6], places[12], places[13]) == (Some(0), Some(2), Some(4), None)

nothing_to_find
    find(&[], Rune(1)) == None
    find(&numbers(1), Rune(0)) == Some(0)

a_million
    let sorted = numbers(1_000_000);
    let mut worst = 0;
    for wanted in [0, 3, 1_500_000, 2_999_997, 2_999_998, 5_000_000] {
        let (place, looks) = count(|| find(&sorted, Rune(wanted)));
        let expected = (wanted % 3 == 0 && wanted < 3_000_000).then_some(wanted as usize / 3);
        assert_eq!(place, expected, "looking for {wanted}");
        worst = worst.max(looks);
    }
    println!("{worst} looks at most. 50 are allowed.");
    worst <= 50
```

## Hints

- `let (mut low, mut high) = (0, sorted.len());` and `while low < high { ... }`
- `let middle = low.midpoint(high);`
- `match sorted[middle].cmp(&wanted) { Ordering::Equal => return Some(middle), Ordering::Less => low = middle + 1, Ordering::Greater => high = middle }`

## Solution

```diff
 mod tally;

 use runes::Rune;
+use std::cmp::Ordering;

 fn find(sorted: &[Rune], wanted: Rune) -> Option<usize> {
-    sorted.iter().position(|rune| *rune == wanted)
+    let (mut low, mut high) = (0, sorted.len());
+    while low < high {
+        let middle = low.midpoint(high);
+        match sorted[middle].cmp(&wanted) {
+            Ordering::Equal => return Some(middle),
+            Ordering::Less => low = middle + 1,
+            Ordering::Greater => high = middle,
+        }
+    }
+    None
```

## Quiz

The list is **not** sorted, and you use a binary search. What happens?

- [ ] it gets a bit slower
- [ ] it panics
- [x] maybe you don't find an item that is there, and you see no error
- [ ] Rust sorts it for you

If you don't know that the list is sorted, use a `HashSet`.
