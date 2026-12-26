---
skill: Entry | `entry` finds a value or starts a new one, in one step.
golden: with .entry
---
# Counting Coins

> There is a big pile of coins on the table. How many are there of each kind?

To count things, you find the entry, or you start with 0. Then you add 1. `entry` does this in one step:

```rust
use std::collections::HashMap;

let mut counts = HashMap::new();
for word in ["a", "b", "a"] {
    *counts.entry(word).or_insert(0) += 1;
}
println!("{} {}", counts["a"], counts["b"]);
```

`or_insert(0)` gives you a `&mut` to the value, new or old. That's why there is a `*` in front.

You can also make groups. Start with an empty list and push into it:

```rust
use std::collections::HashMap;

let mut groups: HashMap<char, Vec<&str>> = HashMap::new();
for fruit in ["apple", "apricot", "banana"] {
    let letter = fruit.chars().next().unwrap_or('?');
    groups.entry(letter).or_default().push(fruit);
}
println!("{:?}", groups[&'a']);
```

`or_default()` starts with an empty value: `0`, `""` or an empty list.

## Task

1. `count_coins` always says 1. Make it count.
2. `word_lengths` groups words by their length, in the order they come: "a bb cc" gives 1: a, and 2: bb, cc.

## Checks

```checks
coins
    let c = count_coins(&["gold", "silver", "gold", "copper", "gold"]);
    c["gold"] == 3
    c["silver"] == 1
    c["copper"] == 1
    c.len() == 3

grouping
    let g = word_lengths("a bb cc ddd e");
    g[&1] == vec!["a", "e"]
    g[&2] == vec!["bb", "cc"]
    g[&3] == vec!["ddd"]
    g.len() == 3
```

## Hints

- `insert` replaces the old count. So it is always 1.
- `*counts.entry(coin.to_string()).or_insert(0) += 1;`
- `groups.entry(word.len()).or_default().push(word.to_string());` for every word of `text.split_whitespace()`.

## Solution

```diff
 fn count_coins(coins: &[&str]) -> HashMap<String, u32> {
     let mut counts = HashMap::new();
     for coin in coins {
-        counts.insert(coin.to_string(), 1);
+        *counts.entry(coin.to_string()).or_insert(0) += 1;
@@
 fn word_lengths(text: &str) -> HashMap<usize, Vec<String>> {
-    todo!()
+    let mut groups: HashMap<usize, Vec<String>> = HashMap::new();
+    for word in text.split_whitespace() {
+        groups.entry(word.len()).or_default().push(word.to_string());
+    }
+    groups
```

## Quiz

What does this print?

```rust
use std::collections::HashMap;

let mut m = HashMap::new();
for w in ["a", "b", "c", "a"] {
    *m.entry(w).or_insert(10) += 1;
}
println!("{}", m["a"]);
```

- [ ] `2`
- [ ] `11`
- [x] `12`
- [ ] `1`

The first "a" starts at 10 and goes to 11. The second one finds the 11 and adds 1.
