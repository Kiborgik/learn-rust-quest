---
skill: Breadth-first search | A queue visits near places first, so the first way is the shortest.
golden: with while let
---
# The Shortest Way

> You throw a stone into the water of the labyrinth. The wave runs into every corridor with the same speed. So it finds the shortest way to every place.

You can search a maze like this wave. First look at all places that are 1 step away, then at all places with 2 steps, then 3 and so on. If you reach a place for the first time, this is the shortest way to it. This is called **breadth-first search**.

You need two things: a **queue** with the places that come next, and a list of the places that you know **already**.

```rust
use std::collections::VecDeque;

let bridges = [(1, 2), (1, 3), (2, 4), (3, 4), (4, 5)];
let mut steps = [None; 6];
steps[1] = Some(0);
let mut queue = VecDeque::from([1]);
while let Some(island) = queue.pop_front() {
    for (a, b) in bridges {
        if a == island && steps[b].is_none() {
            steps[b] = steps[a].map(|n: u32| n + 1);
            queue.push_back(b);
        }
    }
}
println!("{:?}", steps[5]);
```

A `VecDeque` is a list that is fast at both ends. Add new places at the back, and take the next one from the front.

If you take the next one from the **back**, you follow one corridor to its end first. This also finds a way, but maybe not the shortest one.

## Task

`fewest_steps` returns the number of steps on the shortest way from `S` to `E`. You can go up, down, left and right, but not through `#`. If there is no way, return `None`.

The map can begin with an empty line. All rows have the same length.

## Checks

```checks
a_straight_way
    fewest_steps("S..E") == Some(3)
    fewest_steps("SE") == Some(1)

around_the_corner
    fewest_steps("\n#######\n#S..#E#\n#.#.#.#\n#.#...#\n#######") == Some(8)

two_ways
    fewest_steps("S....\n.###.\n.#E..\n.###.\n.....") == Some(8)

locked_in
    fewest_steps("S#E") == None
    fewest_steps("S.#\n.##\n##E") == None

a_big_empty_hall
    let mut rows = vec![vec!['.'; 200]; 200];
    rows[0][0] = 'S';
    rows[199][199] = 'E';
    let map = rows.iter().map(|row| row.iter().collect::<String>()).collect::<Vec<_>>().join("\n");
    fewest_steps(&map) == Some(398)
```

## Hints

- `let rows: Vec<Vec<char>> = map.trim().lines().map(|row| row.chars().collect()).collect();`
- Find `S` with two loops. Store the steps in a `HashMap<(usize, usize), u32>`. It also tells you which places you know already.
- The four neighbors: `[(x + 1, y), (x.wrapping_sub(1), y), (x, y + 1), (x, y.wrapping_sub(1))]`. Below 0 you get a very big number, and then `rows.get(y).and_then(|row| row.get(x))` returns `None`.
- If you take `E` out of the queue, return its steps.

## Solution

```diff
+use std::collections::{HashMap, VecDeque};
+
 fn fewest_steps(map: &str) -> Option<u32> {
-    todo!()
+    let rows: Vec<Vec<char>> = map.trim().lines().map(|row| row.chars().collect()).collect();
+    let mut steps = HashMap::new();
+    let mut queue = VecDeque::new();
+    for (y, row) in rows.iter().enumerate() {
+        for (x, tile) in row.iter().enumerate() {
+            if *tile == 'S' {
+                steps.insert((x, y), 0);
+                queue.push_back((x, y));
+            }
+        }
+    }
+    while let Some((x, y)) = queue.pop_front() {
+        let so_far = steps[&(x, y)];
+        if rows[y][x] == 'E' {
+            return Some(so_far);
+        }
+        for next in [(x + 1, y), (x.wrapping_sub(1), y), (x, y + 1), (x, y.wrapping_sub(1))] {
+            let Some(tile) = rows.get(next.1).and_then(|row| row.get(next.0)) else { continue };
+            if *tile != '#' && !steps.contains_key(&next) {
+                steps.insert(next, so_far + 1);
+                queue.push_back(next);
+            }
+        }
+    }
+    None
```

## Quiz

Why is the first way to a place also the shortest?

- [ ] it isn't the shortest, you have to compare all ways
- [x] because the queue gives you near places before far places
- [ ] because the map is square
- [ ] because `VecDeque` sorts by distance

This is only true if every step costs the same. In the next quest, the steps have different costs.
