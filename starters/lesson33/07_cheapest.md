---
skill: Dijkstra's algorithm | Always go on from the place that is the cheapest so far.
---
# The Cheapest Road

> The short way goes through a swamp, and each step costs 9 gold for new boots. The long way is dry, and each step costs only 1 gold.

If steps have different costs, the nearest place isn't always the best one. So always go on with the place that is the **cheapest** so far. This is called **Dijkstra's algorithm**. Navigation systems use the same idea.

A `BinaryHeap` always returns the **biggest** item first. With `Reverse`, you get the smallest one:

```rust
use std::cmp::Reverse;
use std::collections::BinaryHeap;

let mut open = BinaryHeap::new();
open.push(Reverse((9, "swamp")));
open.push(Reverse((1, "road")));
open.push(Reverse((4, "forest")));
while let Some(Reverse((cost, place))) = open.pop() {
    println!("{place} for {cost}");
}
```

```output
road for 1
forest for 4
swamp for 9
```

Rust compares tuples by their first value. So put the cost first.

The rest is like in the last quest: take the next place and look at its neighbors. If you find a better price for a neighbor, store it.

## Task

Each digit is the price for a step **onto** this field. `cheapest` returns the lowest price from the top left corner to the bottom right corner. The first field is free.

## Checks

```checks
short_ways
    cheapest("5") == 0
    cheapest("12") == 2
    cheapest("19\n11") == 2

around_the_swamp
    cheapest("199\n199\n111") == 4

a_long_way_can_be_cheap
    cheapest("19111\n19191\n11191") == 10

through_the_middle
    cheapest("11999\n91199\n99119\n99911") == 7

a_big_land
    let cost = |x: u32, y: u32| char::from_digit(1 + (x * 7 + y * 13) % 9, 10).unwrap();
    let row = |y: u32| (0..40).map(|x| cost(x, y)).collect::<String>();
    let map = (0..40).map(row).collect::<Vec<_>>().join("\n");
    cheapest(&map) == 264
```

## Hints

- `let costs: Vec<Vec<u32>> = map.lines().map(|row| row.chars().filter_map(|c| c.to_digit(10)).collect()).collect();`
- Start with `open.push(Reverse((0, 0, 0)));` for price, x and y, and keep the best price for each place in a `HashMap`.
- If you take the **last** field out of the heap, you have the lowest price. Return it. This always happens, so write `unreachable!()` after the loop.
- For each neighbor: `let new = price + costs[y][x]; if best.get(&(x, y)).is_none_or(|old| new < *old) { best.insert((x, y), new); open.push(Reverse((new, x, y))); }`

## Solution

```diff
+use std::cmp::Reverse;
+use std::collections::{BinaryHeap, HashMap};
+
 fn cheapest(map: &str) -> u32 {
-    todo!()
+    let costs: Vec<Vec<u32>> = map.lines().map(|row| row.chars().filter_map(|c| c.to_digit(10)).collect()).collect();
+    let goal = (costs[0].len() - 1, costs.len() - 1);
+    let mut best = HashMap::from([((0, 0), 0)]);
+    let mut open = BinaryHeap::from([Reverse((0, 0, 0))]);
+    while let Some(Reverse((price, x, y))) = open.pop() {
+        if (x, y) == goal {
+            return price;
+        }
+        for (x, y) in [(x + 1, y), (x.wrapping_sub(1), y), (x, y + 1), (x, y.wrapping_sub(1))] {
+            let Some(cost) = costs.get(y).and_then(|row| row.get(x)) else { continue };
+            let new = price + cost;
+            if best.get(&(x, y)).is_none_or(|old| new < *old) {
+                best.insert((x, y), new);
+                open.push(Reverse((new, x, y)));
+            }
+        }
+    }
+    unreachable!()
```

## Quiz

Which collection always returns the **smallest** item next?

- [ ] a `VecDeque`
- [ ] a `BinaryHeap`
- [x] a `BinaryHeap` with `Reverse`
- [ ] a `HashSet`

A heap only has to know which item is next. This is faster than sorting the whole list again after every step.
