---
skill: HashMap | With the key you find its value fast, also in a big map.
golden: with .unwrap_or
---
# The Price Ledger

> A shop needs a list of prices. For every name there is a number. Your list is still empty.

A `HashMap` stores pairs: a **key** and a **value**. With the key you find the value very fast, also in a big map.

```rust
use std::collections::HashMap;

let mut prices: HashMap<String, u32> = HashMap::new();
prices.insert(String::from("apple"), 3);
if let Some(price) = prices.get_mut("apple") {
    *price += 1;
}
println!("{:?} {:?}", prices.get("apple"), prices.get("pear"));
```

```output
Some(4) None
```

- `insert` replaces an old entry with the same key.
- `get` gives an `Option<&u32>`. For a plain number write `prices.get("apple").copied().unwrap_or(0)`.
- `for (name, price) in &prices` visits all entries, in **random** order. `prices.values()` gives only the values.

## Task

1. `ledger`: a sword costs 50, a shield 30, a potion 5.
2. `price_of` returns 0 for unknown items.
3. `raise_price` adds the amount and returns `true`, or returns `false` if the item doesn't exist.
4. `total_value` is the sum of all prices.

## Checks

```checks
building
    let m = ledger();
    m.len() == 3
    m.get("sword") == Some(&50)

prices
    let m = ledger();
    price_of(&m, "shield") == 30
    price_of(&m, "dragon") == 0

raising
    let mut m = ledger();
    raise_price(&mut m, "potion", 2)
    price_of(&m, "potion") == 7
    !raise_price(&mut m, "unicorn", 2)
    m.len() == 3

totals
    total_value(&ledger()) == 85
```

## Hints

- `map.insert(String::from("sword"), 50);` and two more.
- `map.get(item).copied().unwrap_or(0)`
- `if let Some(price) = map.get_mut(item) { *price += amount; true } else { false }`
- `let mut total = 0; for price in map.values() { total += price; } total`

## Solution

```diff
 fn ledger() -> HashMap<String, u32> {
     let mut map = HashMap::new();
+    map.insert(String::from("sword"), 50);
+    map.insert(String::from("shield"), 30);
+    map.insert(String::from("potion"), 5);
@@
 fn price_of(map: &HashMap<String, u32>, item: &str) -> u32 {
-    map.get(item)
+    map.get(item).copied().unwrap_or(0)
@@
 fn raise_price(map: &mut HashMap<String, u32>, item: &str, amount: u32) -> bool {
-    todo!()
+    if let Some(price) = map.get_mut(item) {
+        *price += amount;
+        true
+    } else {
+        false
+    }
@@
 fn total_value(map: &HashMap<String, u32>) -> u32 {
-    todo!()
+    let mut total = 0;
+    for price in map.values() {
+        total += price;
+    }
+    total
```

## Quiz

What does this print?

```rust
use std::collections::HashMap;

let mut m = HashMap::new();
m.insert("a", 1);
let old = m.insert("a", 2);
println!("{old:?} {}", m["a"]);
```

- [ ] `None 2`
- [x] `Some(1) 2`
- [ ] `Some(2) 2`
- [ ] `None 1`

Each key exists only once. The second `insert` replaces the value and returns the old one.
