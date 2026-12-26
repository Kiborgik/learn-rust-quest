---
skill: Iterators | `next` gives one item. Nothing happens until somebody asks.
must: next
---
# Downstream

> The river brings you one thing after the other. You ask for the next one, until there is nothing left.

An **iterator** has a method `next`. It gives `Some(item)`, and `None` at the end:

```rust
let v = vec![10, 20];
let mut it = v.iter();
println!("{:?} {:?} {:?}", it.next(), it.next(), it.next());
```

| You write | You get |
|---|---|
| `v.iter()` | `&T`, to read |
| `v.iter_mut()` | `&mut T`, to change |
| `v.into_iter()` | `T`. After that, `v` is gone |

Iterators are **lazy**. A `map` alone does nothing. Something has to ask for the results:

```rust
let v = vec![1, 2, 3];
let sum: i32 = v.iter().sum();
let doubled: Vec<i32> = v.iter().map(|x| x * 2).collect();
println!("{sum} {doubled:?}");
```

`sum` and `collect` can make many types. So write which type you want.

## Task

1. `first_two` returns the first two items. Use `next`.
2. In `total`, the type of `sum` is missing.
3. `boost_all` should add 10 to every value, but nothing happens. Read the warning.
4. `into_names` takes the party and returns only the names.

## Checks

```checks
firsts
    first_two(&[7, 8, 9]) == (Some(&7), Some(&8))
    first_two(&[7]) == (Some(&7), None)

totals
    total(&[1, 2, 3]) == 6

boosting
    let mut s = vec![1, 2];
    boost_all(&mut s);
    s == vec![11, 12]

names
    let party = vec![(String::from("Ferris"), 3), (String::from("Corro"), 5)];
    into_names(party) == vec!["Ferris", "Corro"]
```

## Hints

- `(it.next(), it.next())`
- `let sum: u32 = items.iter().sum();`
- `for s in stats.iter_mut() { *s += 10; }`
- `for (name, _) in party.into_iter() { names.push(name); }`

## Solution

```diff
 fn first_two(items: &[u32]) -> (Option<&u32>, Option<&u32>) {
     let mut it = items.iter();
-    todo!()
+    (it.next(), it.next())
@@
 fn total(items: &[u32]) -> u32 {
-    let sum = items.iter().sum();
+    let sum: u32 = items.iter().sum();
@@
 fn boost_all(stats: &mut [u32]) {
-    stats.iter().map(|s| s + 10);
+    for s in stats.iter_mut() {
+        *s += 10;
+    }
@@
 fn into_names(party: Vec<(String, u32)>) -> Vec<String> {
-    todo!()
+    let mut names = Vec::new();
+    for (name, _) in party.into_iter() {
+        names.push(name);
+    }
+    names
```

## Quiz

How many times does this print "x"?

```rust
let v = vec![1, 2, 3];
let it = v.iter().map(|n| {
    println!("x");
    n * 2
});
# let _ = it;
```

- [ ] 3
- [x] 0
- [ ] 1
- [ ] 6

An iterator does nothing until something asks for an item. Here nothing asks. The compiler also warns you about this.
