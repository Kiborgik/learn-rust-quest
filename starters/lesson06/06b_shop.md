---
skill: Hiding the details | A struct can keep maps and lists behind a few methods.
---
# Open for Business

> A small shop is free. It is empty, and now it is yours.

Now you use everything from this region: a struct with a map, a list and a few methods. The file is nearly empty. You write the code.

## Task

Write `struct Shop` with three fields: `stock: HashMap<String, u32>`, `gold: u32` and `log: Vec<String>`. Then its methods:

- `Shop::new(gold)` starts with that gold, an empty stock and an empty log.
- `restock(item, amount)` adds to what is already there. An item is always one word.
- `quantity(item)` is the amount in stock, 0 for unknown items.
- `sell(item, amount, price_each)` returns `false` and changes nothing if there isn't enough. Otherwise it lowers the stock, adds the gold, writes "sold 2 apple" into the log and returns `true`. An item that hits 0 is **removed** from the map.
- `inventory_report()` lists everything in alphabetical order: "apple x3, bread x1".
- `best_seller()` is the item with the most lines in the log, or `None`. On a tie, the first in the alphabet wins.
- `log()` lends out the log as a `&[String]`.

## Checks

```checks
fn shop() -> Shop {
    let mut s = Shop::new(100);
    s.restock("apple", 5);
    s.restock("bread", 2);
    s.restock("apple", 1);
    s
}

stock
    let s = shop();
    s.quantity("apple") == 6
    s.quantity("bread") == 2
    s.quantity("caviar") == 0
    s.gold == 100

selling
    let mut s = shop();
    s.sell("apple", 4, 3)
    s.quantity("apple") == 2
    s.gold == 112
    !s.sell("apple", 10, 3)
    s.quantity("apple") == 2
    s.gold == 112
    !s.sell("caviar", 1, 100)
    s.sell("bread", 2, 5)
    !s.stock.contains_key("bread")

report
    let mut s = shop();
    s.restock("cheese", 1);
    s.inventory_report() == "apple x6, bread x2, cheese x1"
    Shop::new(0).inventory_report() == ""

best_seller
    let mut s = shop();
    s.best_seller() == None
    s.sell("bread", 1, 1);
    s.sell("apple", 1, 1);
    s.sell("apple", 1, 1);
    s.sell("bread", 1, 1);
    s.best_seller() == Some(String::from("apple"))
    s.sell("apple", 1, 1);
    s.best_seller() == Some(String::from("apple"))

log
    let mut s = shop();
    s.sell("apple", 2, 1);
    s.log() == &[String::from("sold 2 apple")]
```

## Hints

- `use std::collections::{BTreeMap, HashMap};` and `*self.stock.entry(item.to_string()).or_insert(0) += amount;`
- In `sell`: `let have = self.quantity(item); if have < amount { return false; }`. If `have == amount`, call `self.stock.remove(item)`.
- For the report, copy the stock into a `BTreeMap`, build the parts with `format!`, then `.join(", ")`.
- The item is the third word of a log line: `line.split_whitespace().nth(2)`. Count in a `BTreeMap` and keep the best with `>`, not `>=`.

## Solution

```diff
+use std::collections::{BTreeMap, HashMap};
+
+struct Shop {
+    stock: HashMap<String, u32>,
+    gold: u32,
+    log: Vec<String>,
+}
+
+impl Shop {
+    fn new(gold: u32) -> Self {
+        Shop { stock: HashMap::new(), gold, log: Vec::new() }
+    }
+
+    fn restock(&mut self, item: &str, amount: u32) {
+        *self.stock.entry(item.to_string()).or_insert(0) += amount;
+    }
+
+    fn quantity(&self, item: &str) -> u32 {
+        self.stock.get(item).copied().unwrap_or(0)
+    }
+
+    fn sell(&mut self, item: &str, amount: u32, price_each: u32) -> bool {
+        let have = self.quantity(item);
+        if have < amount {
+            return false;
+        }
+        if have == amount {
+            self.stock.remove(item);
+        } else {
+            self.stock.insert(item.to_string(), have - amount);
+        }
+        self.gold += amount * price_each;
+        self.log.push(format!("sold {amount} {item}"));
+        true
+    }
+
+    fn inventory_report(&self) -> String {
+        let mut sorted = BTreeMap::new();
+        for (item, amount) in &self.stock {
+            sorted.insert(item, amount);
+        }
+        let mut parts = Vec::new();
+        for (item, amount) in sorted {
+            parts.push(format!("{item} x{amount}"));
+        }
+        parts.join(", ")
+    }
+
+    fn best_seller(&self) -> Option<String> {
+        let mut counts = BTreeMap::new();
+        for line in &self.log {
+            if let Some(item) = line.split_whitespace().nth(2) {
+                *counts.entry(item).or_insert(0) += 1;
+            }
+        }
+        let mut best = None;
+        let mut most = 0;
+        for (item, count) in counts {
+            if count > most {
+                most = count;
+                best = Some(item.to_string());
+            }
+        }
+        best
+    }
+
+    fn log(&self) -> &[String] {
+        &self.log
+    }
+}
+
 fn main() {
```

## Quiz

You need word counts, printed in the same order every time. Which one fits best?

- [ ] `HashMap<String, u32>`
- [ ] `Vec<String>`
- [ ] `HashSet<String>`
- [x] `BTreeMap<String, u32>`

It counts like a `HashMap` and is always sorted by key.
