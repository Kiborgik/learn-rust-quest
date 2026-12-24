# 33 · The Labyrinth

Cheat sheet for fast algorithms.

## How work grows

| Name | Happens when | 1,000 items | 1,000,000 items |
|---|---|---|---|
| O(1) | you look once, like in a `HashMap` | 1 | 1 |
| O(log n) | you halve it every time | 10 | 20 |
| O(n) | one loop | 1,000 | 1,000,000 |
| O(n log n) | sorting | 10,000 | 20,000,000 |
| O(n²) | a loop in a loop | 1,000,000 | 1,000,000,000,000 |

## Which collection?

| You want | Use |
|---|---|
| items in order | `Vec` |
| to take from both ends | `VecDeque` |
| "is it in there?" | `HashSet` |
| to find by name | `HashMap` |
| to find by name, sorted | `BTreeMap` |
| always the biggest one next | `BinaryHeap` |
| always the smallest one next | `BinaryHeap` with `Reverse` |

## Classic tricks

| Problem | Trick |
|---|---|
| find an item in a sorted list | binary search: `binary_search`, `partition_point` |
| is it sorted at all? | `is_sorted()`, `is_sorted_by_key(f)` |
| the middle of two numbers | `low.midpoint(high)` |
| sort by several things | `.cmp(...).then(...)` |
| sort `f64` | `f64::total_cmp` |
| the best 7 days in a row | a sliding window: add the new day, subtract the oldest one |
| you need the same small answer many times | write it down, so you only calculate it once |
| the shortest way in a maze | breadth-first search with a `VecDeque` |
| the cheapest way, if steps have costs | Dijkstra's algorithm with a `BinaryHeap` |
| visit every place once | a list of places that come next, and a set of known places |

```rust
use std::cmp::Reverse;
use std::collections::BinaryHeap;

let mut open = BinaryHeap::from([Reverse((7, "far")), Reverse((2, "near"))]);
while let Some(Reverse((cost, place))) = open.pop() {
    println!("{place} {cost}");
}
```

First make it right. Then measure. Then make it fast, if you have to.
