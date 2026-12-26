---
skill: Loop labels | With a label, you can end the outer loop from the inner one.
must: continue
---
# The Nested Mines

> An old mine has many tunnels. Stones block some of them. Some gems are cursed. Be careful.

`break` ends only the **inner** loop. To end the outer loop, give it a name. The name starts with a `'` and is called a **label**:

```rust
'search: for x in 1..10 {
    for y in 1..10 {
        if x * y == 42 {
            println!("found {x} * {y}");
            break 'search;
        }
    }
}
```

`continue 'search` works too. It jumps to the next `x`.

A mine is an array of rows: `[[u32; 4]; 3]` is 3 rows of 4 numbers.

## Task

1. `gems_before_cave_in` digs row by row and collects gems. A `0` means stones, and then **all** digging has to stop. Now it stops only one row.
2. `safe_rows` counts the rows without a cursed gem. A cursed gem is a `13`. Use `continue` with a label.

## Checks

```checks
cave_in_stops_everything
    let mine = [[1, 2, 3, 4], [5, 0, 7, 8], [9, 9, 9, 9]];
    gems_before_cave_in(mine) == 15

no_cave_in
    let mine = [[1, 1, 1, 1], [1, 1, 1, 1], [1, 1, 1, 1]];
    gems_before_cave_in(mine) == 12

cursed_rows
    let mine = [[1, 13, 1, 1], [2, 2, 2, 2], [3, 3, 3, 13]];
    safe_rows(mine) == 1
    let clean = [[1, 2, 3, 4], [5, 6, 7, 8], [9, 10, 11, 12]];
    safe_rows(clean) == 3
```

## Hints

- A `break` without a label only ends the loop over the cells.
- Name the outer loop: `'mine: for row in mine {`, then `break 'mine;`
- In `safe_rows`, on a 13 write `continue 'rows;`. Below the inner loop, add 1 to the count: you only get there if no 13 showed up.

## Solution

```diff
 fn gems_before_cave_in(mine: [[u32; 4]; 3]) -> u32 {
     let mut gems = 0;
-    for row in mine {
+    'mine: for row in mine {
         for cell in row {
             if cell == 0 {
-                break;
+                break 'mine;
@@
 fn safe_rows(mine: [[u32; 4]; 3]) -> u32 {
-    todo!()
+    let mut safe = 0;
+    'rows: for row in mine {
+        for cell in row {
+            if cell == 13 {
+                continue 'rows;
+            }
+        }
+        safe += 1;
+    }
+    safe
```

## Quiz

What does this print?

```rust
let mut count = 0;
'outer: for _ in 0..3 {
    for b in 0..3 {
        if b == 1 {
            continue 'outer;
        }
        count += 1;
    }
}
println!("{count}");
```

- [ ] `9`
- [ ] `6`
- [ ] `0`
- [x] `3`

In each round of the outer loop, `count` goes up once, for `b = 0`. At `b = 1` the next outer round starts. There are 3 rounds.
