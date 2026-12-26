---
skill: Capacity | `with_capacity` asks for the memory only once.
uses: scales.rs tally.rs
---
# Ask for Memory Once

> A family lives in a room for four. A fifth child comes, so they move to a room for eight. Then to a room for sixteen. Each time they have to carry **everything** to the new room.

A `Vec` grows in the same way. Its items are in one piece of memory. If this piece is full, the `Vec` asks for a bigger one and moves everything into it.

If a program asks for memory, this is called an **allocation**. It is quite slow. In this region, the tests count your allocations.

If you know how many items you need, say it at the start:

```rust
let mut guests = Vec::with_capacity(100);
println!("{} of {}", guests.len(), guests.capacity());
guests.extend(1..=100);
println!("{} of {}", guests.len(), guests.capacity());
```

```output
0 of 100
100 of 100
```

`collect` does this for you if the iterator knows its length.

A `String` is a `Vec` of bytes, so it works in the same way. With `push_str` and `push` you add text to it.

## Task

Both functions return the right result. But they ask for memory again and again. **One** allocation for each function is enough.

## Checks

```checks
use tally::count;

still_right
    squares(4) == [0, 1, 4, 9]
    banner(&["Lumi", "Corro"]) == "Lumi!Corro!"
    banner(&[]) == ""

squares_with_one_allocation
    let (all, moves) = count(|| squares(1000));
    println!("{moves} allocations. One is enough.");
    all.len() == 1000
    moves <= 1

banner_with_one_allocation
    let names = ["somebody with a long name"; 100];
    let (text, moves) = count(|| banner(&names));
    println!("{moves} allocations. One is enough.");
    text.len() == 2600
    moves <= 1
```

## Hints

- `Vec::with_capacity(count as usize)`, or the whole thing as `(0..count).map(|n| n * n).collect()`
- How long will the banner be? `let length = names.iter().map(|name| name.len() + 1).sum();`
- `let mut text = String::with_capacity(length);` and then `text.push_str(name); text.push('!');`

## Solution

```diff
 fn squares(count: u64) -> Vec<u64> {
-    let mut all = Vec::new();
-    for n in 0..count {
-        all.push(n * n);
-    }
-    all
+    (0..count).map(|n| n * n).collect()
@@
 fn banner(names: &[&str]) -> String {
-    let mut text = String::new();
+    let length = names.iter().map(|name| name.len() + 1).sum();
+    let mut text = String::with_capacity(length);
     for name in names {
-        text = text + name + "!";
+        text.push_str(name);
+        text.push('!');
```

## Quiz

You push 1,000 items into an empty `Vec`. How often does it need new memory?

- [ ] never
- [x] about ten times
- [ ] 1,000 times
- [ ] once

Its size doubles each time: 4, 8, 16 and so on, up to 1,024. This isn't bad. But if you know the number of items, one allocation is better than ten.
