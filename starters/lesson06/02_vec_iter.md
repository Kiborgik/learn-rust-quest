---
skill: Three ways to loop | `&v` reads the items, `&mut v` changes them, `v` takes them.
---
# Inventory Check

> A helper counts and repairs your things. But he makes mistakes: he should borrow here, and take something there.

There are three ways to loop over a `Vec`. You can read the items, change them, or take them:

```rust
let mut v = vec![1, 2, 3];
for n in &v {
    println!("read {n}");
}
for n in &mut v {
    *n *= 10;
}
for n in v {
    println!("mine: {n}");
}
```

The last loop takes all items out of `v`. After it, `v` is gone.

The next code has a bug. In some other languages, it crashes the program:

```rust,compile_fail
let mut v = vec![1, 2, 3];
let first = &v[0];
v.push(4);
println!("{first}");
```

`push` may move the whole list to a bigger place in memory. Then `first` would point to the old place. So Rust doesn't compile this.

## Task

Three of the four functions don't compile:

- `repair_all` adds 10 to every item.
- `duplicate_first` adds a feather (weight 1) and then a copy of the first weight.
- `shout_all` takes the names and returns them with a "!".

## Checks

```checks
totals
    total(&[1, 2, 3]) == 6

repairs
    let mut v = vec![0, 5, 90];
    repair_all(&mut v);
    v == vec![10, 15, 100]

duplicates
    let mut v = vec![4, 2];
    duplicate_first(&mut v);
    v == vec![4, 2, 1, 4]

shouting
    let names = vec![String::from("hi"), String::from("yo")];
    shout_all(names) == vec!["hi!", "yo!"]
```

## Hints

- `d` is a `&mut u32`. Change the value behind it: `*d += 10;`
- In `duplicate_first`, copy the number out first: `let first = weights[0];`
- `n + "!"` needs a `String` that it owns. Use the loop `for n in names`.

## Solution

```diff
 fn repair_all(durability: &mut [u32]) {
     for d in durability {
-        d += 10;
+        *d += 10;
@@
 fn duplicate_first(weights: &mut Vec<u32>) {
-    let first = &weights[0];
+    let first = weights[0];
     weights.push(1);
-    weights.push(*first);
+    weights.push(first);
@@
 fn shout_all(names: Vec<String>) -> Vec<String> {
     let mut out = Vec::new();
-    for n in &names {
+    for n in names {
```

## Quiz

Which loop changes the items **and** lets you use `v` afterwards?

- [ ] `for x in v`
- [ ] `for x in &v`
- [x] `for x in &mut v`
- [ ] `for x in v.clone()`

`&mut v` only borrows the list, so you can use `v` afterwards. `for x in v` takes the list. With `v.clone()` you change a copy.
