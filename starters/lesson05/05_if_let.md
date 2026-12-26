---
skill: If let | `if let` is a `match` for one single pattern.
must: if let, matches!
---
# Quick Glances

> Sometimes you only want to know one thing: is something there or not?

If only one pattern is interesting, a `match` is too long. There are four short forms.

`if let` runs if the pattern fits. `let ... else` leaves the function if it doesn't fit:

```rust
fn greet(name: Option<&str>) -> String {
    let Some(name) = name else {
        return String::from("Who's there?");
    };
    format!("Hi, {name}!")
}

if let Some(first) = "crab".chars().next() {
    println!("{first} {}", greet(Some("Ferris")));
}
```

`while let` repeats while the pattern fits. `matches!` gives `true` or `false`:

```rust
let mut stack = vec![1, 2, 3];
while let Some(top) = stack.pop() {
    println!("{top}");
}
println!("{}", matches!(Some(7), Some(_)));
```

`vec![1, 2, 3]` is a list that can grow and shrink. `pop` removes the last item and returns it, or gives `None`.

## Task

1. `describe_drop`: "You found: Amulet" or "Nothing here". Use `if let`.
2. `first_even` returns -1 if there is no even number.
3. `drain_stack` removes all items and returns their sum.
4. `count_fire` counts the fire spells. Use `matches!`.

## Checks

```checks
drops
    describe_drop(Some("Amulet")) == "You found: Amulet"
    describe_drop(None) == "Nothing here"

evens
    first_even(&[3, 5, 8, 9]) == 8
    first_even(&[1, 3]) == -1

emptying_the_stack
    let mut stack = vec![1, 2, 3, 4];
    drain_stack(&mut stack) == 10
    stack.is_empty()

fire
    let spells = [Spell::Fire(3), Spell::Heal, Spell::Fire(9), Spell::Ice(2)];
    count_fire(&spells) == 2
    count_fire(&[]) == 0
```

## Hints

- `if let Some(item) = drop { format!("You found: {item}") } else { String::from("Nothing here") }`
- `let Some(n) = find_even(nums) else { return -1; };`
- `while let Some(item) = stack.pop() {`
- Inside a `for` loop: `if matches!(spell, Spell::Fire(_)) { count += 1; }`

## Solution

```diff
 fn describe_drop(drop: Option<&str>) -> String {
-    todo!()
+    if let Some(item) = drop { format!("You found: {item}") } else { String::from("Nothing here") }
@@
 fn first_even(nums: &[i32]) -> i32 {
-    let Some(n) = find_even(nums);
+    let Some(n) = find_even(nums) else {
+        return -1;
+    };
@@
 fn drain_stack(stack: &mut Vec<u32>) -> u32 {
     let mut total = 0;
-    while let item = stack.pop() {
+    while let Some(item) = stack.pop() {
@@
 fn count_fire(spells: &[Spell]) -> usize {
-    todo!()
+    let mut count = 0;
+    for spell in spells {
+        if matches!(spell, Spell::Fire(_)) {
+            count += 1;
+        }
+    }
+    count
```

## Quiz

What does this print?

```rust
let mut v = vec![1, 2, 3];
let mut s = 0;
while let Some(x) = v.pop() {
    if x == 2 {
        break;
    }
    s += x;
}
println!("{s} {}", v.len());
```

- [x] `3 1`
- [ ] `6 0`
- [ ] `1 2`
- [ ] `3 2`

First `pop` gives 3, so `s` is 3. Then it gives 2, and the loop ends. Only the 1 is left.
