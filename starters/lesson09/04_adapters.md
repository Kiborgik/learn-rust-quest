---
skill: Iterator chains | `map` and `filter` are steps, and `collect` runs them.
ban: for * in, while, .push(
golden: with .zip
---
# Step by Step

> On the way down the river, every step changes something. You put the steps in a row.

Each step takes an iterator and gives you a new one. At the end you `collect`:

```rust
let names = ["Ferris", "Corro", "Gopher"];
let long: Vec<String> = names
    .iter()
    .enumerate()
    .filter(|(_, name)| name.len() > 5)
    .map(|(i, name)| format!("{i}={name}"))
    .collect();
println!("{long:?}");
```

| Step | Does |
|---|---|
| `map(f)` | changes every item |
| `filter(f)` | keeps items where `f` says `true` |
| `enumerate()` | adds the position: `(0, item)` |
| `zip(other)` | makes pairs with the items of a second iterator |
| `rev()`, `take(n)`, `skip(n)` | backwards, only the first `n`, all but the first `n` |
| `copied()` | turns `&u32` into `u32` |

`filter` gets a reference to each item. So after `copied()`, write `filter(|&x| x > 3)`.

`collect` can make different types: a `Vec`, a `String`, or a `HashMap` from pairs. It makes the type that you write.

## Task

Write one chain of steps for each function. No loops, no `push`.

1. `squares`: every number times itself.
2. `strong`: only the numbers above 50.
3. `numbered`: "1. Ferris", "2. Corro".
4. `scoreboard`: a map with the score of each name.
5. `last_n_reversed`: the last `n` items, backwards.
6. `shout_words`: "go west" becomes "GO-WEST".

## Checks

```checks
squaring
    squares(&[1, 2, 3]) == vec![1, 4, 9]

filtering
    strong(&[10, 60, 51, 50, 99]) == vec![60, 51, 99]

numbering
    numbered(&["Ferris", "Corro"]) == vec!["1. Ferris", "2. Corro"]

scores
    let board = scoreboard(&["a", "b", "c"], &[5, 7]);
    board.len() == 2
    board["a"] == 5
    board["b"] == 7

reversing
    last_n_reversed(&[1, 2, 3, 4, 5], 2) == vec![5, 4]

shouting
    shout_words("go  west young crab") == "GO-WEST-YOUNG-CRAB"
```

## Hints

- `nums.iter().map(|x| x * x).collect()` and `powers.iter().copied().filter(|&p| p > 50).collect()`
- `names.iter().enumerate().map(|(i, name)| format!("{}. {name}", i + 1)).collect()`
- `names.iter().zip(scores).map(|(name, score)| (name.to_string(), *score)).collect()`
- `items.iter().rev().take(n).copied().collect()`. Collect the words into a `Vec<String>` first, then `.join("-")`.

## Solution

```diff
 fn squares(nums: &[u32]) -> Vec<u32> {
-    todo!()
+    nums.iter().map(|x| x * x).collect()
@@
 fn strong(powers: &[u32]) -> Vec<u32> {
-    todo!()
+    powers.iter().copied().filter(|&p| p > 50).collect()
@@
 fn numbered(names: &[&str]) -> Vec<String> {
-    todo!()
+    names.iter().enumerate().map(|(i, name)| format!("{}. {name}", i + 1)).collect()
@@
 fn scoreboard(names: &[&str], scores: &[u32]) -> HashMap<String, u32> {
-    todo!()
+    names.iter().zip(scores).map(|(name, score)| (name.to_string(), *score)).collect()
@@
 fn last_n_reversed(items: &[u32], n: usize) -> Vec<u32> {
-    todo!()
+    items.iter().rev().take(n).copied().collect()
@@
 fn shout_words(text: &str) -> String {
-    todo!()
+    let words: Vec<String> = text.split_whitespace().map(|word| word.to_uppercase()).collect();
+    words.join("-")
```

## Quiz

What is in `v`?

```rust
let v: Vec<i32> = (1..=6).filter(|x| x % 2 == 1).map(|x| x * 10).skip(1).collect();
# assert_eq!(v, [30, 50]);
```

- [ ] `[10, 30, 50]`
- [x] `[30, 50]`
- [ ] `[20, 40, 60]`
- [ ] `[40, 60]`

1, 3 and 5 are odd, so `filter` keeps them. `map` makes 10, 30 and 50. `skip(1)` leaves out the first one.
