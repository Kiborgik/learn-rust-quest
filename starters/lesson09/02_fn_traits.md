---
skill: Fn, FnMut, FnOnce | A closure reads, changes, or uses up what it captured.
---
# Three Kinds of Closures

> There are three kinds of closures. The first only reads. The second changes something. The third takes a value for itself.

A closure can use variables from outside. This is called **capturing**. What the closure does with these variables decides its trait:

| Trait | The closure | You can call it |
|---|---|---|
| `Fn` | reads | many times |
| `FnMut` | changes | many times |
| `FnOnce` | takes a value for itself | once |

```rust
let mut count = 0;
let mut tick = || count += 1;
tick();
tick();
println!("{count}");
```

`tick` changes `count`, so it is an `FnMut`. Its variable needs a `mut`. A parameter needs it, too: `mut f: impl FnMut()`.

A closure normally **borrows** its variables. But if a function returns a closure, the variables of the function are gone. So the closure has to own them. For this you write `move`:

```rust
fn adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}

println!("{}", adder(5)(1));
```

## Task

1. `count_hits` counts rolls of 10 and more.
2. `make_multiplier` returns a closure. The closure still needs `factor` after the function ends.
3. `run_twice` should also accept closures that change something.

## Checks

```checks
hits
    count_hits(&[3, 12, 15, 9]) == 2
    count_hits(&[]) == 0

multipliers
    let double = make_multiplier(2);
    let ten = make_multiplier(10);
    double(21) == 42
    ten(3) == 30

twice
    let mut log = Vec::new();
    run_twice(|| log.push("boom"));
    log == vec!["boom", "boom"]
```

## Hints

- `record` changes `hits`, so write `let mut record`.
- `move |x| x * factor`
- `fn run_twice(mut f: impl FnMut())`

## Solution

```diff
 fn count_hits(rolls: &[u32]) -> u32 {
     let mut hits = 0;
-    let record = |roll: u32| {
+    let mut record = |roll: u32| {
@@
 fn make_multiplier(factor: u32) -> impl Fn(u32) -> u32 {
-    |x| x * factor
+    move |x| x * factor
 }

-fn run_twice(f: impl Fn()) {
+fn run_twice(mut f: impl FnMut()) {
```

## Quiz

Which trait does this closure get?

```rust
let s = String::from("hi");
let c = move || s;
# c();
```

- [ ] `Fn`
- [ ] `FnMut`
- [x] `FnOnce`
- [ ] none of them

The call returns the `String`. After that, the closure has no `String` anymore, so you can call it only once.
