---
skill: Move closures | With `move`, a thread owns everything that it uses.
---
# Packing Supplies

> A bee flies far away. It needs its own food, because it can't come back to eat.

A thread can run longer than the function that started it. So it can't **borrow** from that function:

```rust,compile_fail
use std::thread;

let name = String::from("Ferris");
thread::spawn(|| println!("{name}"));
```

With `move`, the thread owns everything that it uses:

```rust
use std::thread;

let name = String::from("Ferris");
let worker = thread::spawn(move || println!("{name}"));
worker.join().unwrap();
```

If several threads need the same thing, give each its own copy. Clone it **before** the `move`, inside of the loop:

```rust
use std::thread;

let map = String::from("map");
for i in 0..2 {
    let map = map.clone();
    thread::spawn(move || println!("{i} has a {map}")).join().unwrap();
}
println!("I still have my {map}");
```

## Task

1. In `pack_and_count`, the thread has to own the backpack.
2. In `three_scouts`, every scout needs a map. At the end, the function returns the original map.

## Checks

```checks
packing
    pack_and_count() == 3

scouting
    let (reports, map) = three_scouts(String::from("Hive map"));
    reports == vec!["Hive map #0", "Hive map #1", "Hive map #2"]
    map == "Hive map"
```

## Hints

- `thread::spawn(move || backpack.len())`
- The first round of the loop takes the map. So begin each round with `let map = map.clone();`

## Solution

```diff
 fn pack_and_count() -> usize {
     let backpack = vec!["rope", "torch", "bread"];
-    let handle = thread::spawn(|| backpack.len());
+    let handle = thread::spawn(move || backpack.len());
@@
 fn three_scouts(map: String) -> (Vec<String>, String) {
     let mut handles = Vec::new();
     for i in 0..3 {
+        let map = map.clone();
```

## Quiz

Why does `thread::spawn` want to own its data?

- [ ] borrowed data is slower
- [x] the thread may still run when the function and its variables are gone
- [ ] `move` makes the code safe for threads by itself
- [ ] it's only a habit

A reference would then point to something that doesn't exist anymore.
