---
skill: Debugging | Take one wrong line, find its cause, and look again.
fight: lines lies
---
# The Bazaar Baron

> The Baron shows you his books. "They are perfect," he says. But many lines are wrong. Find them all.

```art
              _______
             |_______|
          ___|_______|___
           /  _     _  \
          |   $     $   |
          |      ^      |
           \   ______  /
            \__\____/_/
         ____/  \/  \____
        /   |   []   |   \
       /    |   []   |    \
      |  $  |   []   |  $  |
      |_____|___[]___|_____|
```

This time you don't write a program. You **debug** one: you look for its bugs. There is one bug in every function. The program runs, but nearly every line of its report is wrong. The HP bar counts the wrong lines.

Take one wrong line. Find the function that makes it. Fix the function, and look at the report again.

## Task

Fix all bugs. Rows and names are in alphabetical order.

```output
item    sold   total
apple     12    6.00
bread      4   10.00
cheese     1    7.50
map        2   11.00
Together: 34.50 gold
Best seller: apple
Never sold: rope, torch
Came back: Corro, Ferris
```

"Came back" lists everybody who bought something more than once.

## Hints

- Run it twice. The rows have a different order each time. The reason is the `HashMap`.
- `sold` keeps only the last sale of each item. `earned` forgets how many were sold.
- The rows use the same widths as the title: `"{item:<8}{sold:>4}{earned:>8.2}"`
- In `came_back`, count the visits in a `BTreeMap` first. Then keep the names with more than one.

## Solution

```diff
-use std::collections::HashMap;
+use std::collections::BTreeMap;
@@
-fn sold() -> HashMap<&'static str, u32> {
-    let mut sold = HashMap::new();
+fn sold() -> BTreeMap<&'static str, u32> {
+    let mut sold = BTreeMap::new();
     for sale in &SALES {
-        sold.insert(sale.item, sale.amount);
+        *sold.entry(sale.item).or_insert(0) += sale.amount;
@@
 fn earned(item: &str) -> f64 {
     let mut sum = 0.0;
     for sale in &SALES {
         if sale.item == item {
-            sum += sale.price;
+            sum += sale.price * sale.amount as f64;
@@
 fn row(item: &str, sold: u32, earned: f64) -> String {
-    format!("{item} {sold} {earned}")
+    format!("{item:<8}{sold:>4}{earned:>8.2}")
@@
 fn best_seller() -> &'static str {
     let mut best = ("nobody knows", 0);
     for (item, amount) in sold() {
-        if amount < best.1 {
+        if amount > best.1 {
@@
 fn never_sold() -> Vec<&'static str> {
     let mut names = Vec::new();
     for item in STOCK {
-        if sold().contains_key(item) {
+        if !sold().contains_key(item) {
@@
 fn came_back() -> Vec<&'static str> {
-    let mut names = Vec::new();
+    let mut visits = BTreeMap::new();
     for sale in &SALES {
-        names.push(sale.buyer);
+        *visits.entry(sale.buyer).or_insert(0) += 1;
     }
+    let mut names = Vec::new();
+    for (buyer, count) in visits {
+        if count > 1 {
+            names.push(buyer);
+        }
+    }
```

## Quiz

A report has ten wrong lines. What is the best first step?

- [ ] rewrite the program
- [x] take one wrong line and find the code that makes it
- [ ] change something and see if it gets better
- [ ] add the right text to the output by hand

With one line, you look for one bug. If you change many things at once, you don't know what helped.
