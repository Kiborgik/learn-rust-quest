---
skill: Choosing parameters | Take `&` to read, `&mut` to change, the value to keep it.
---
# The Toll Gate

> The gatekeeper asks one question about each function: does it read the value, change it, or keep it?

Before you write a function, choose the right type for its parameter. What does the function do with the value?

| It... | Takes |
|---|---|
| only reads text | `&str` |
| only reads a list | `&[T]` |
| changes it for the caller | `&mut T` |
| keeps it | `T` |

`T` stands for any type.

This file has no functions yet. The tests show how each function is **called**. For example, `add_title(&mut name)` means that the function may change the name.

## Task

Write all six:

- `count_char` counts a character in a text. `text.chars()` gives the characters one by one.
- `add_title` adds " the Brave" to a name, in place.
- `double_all` doubles every number in a slice, in place.
- `take_and_shout` keeps a `String` and returns it in capital letters with a "!".
- `longest_len` is the length of the longest word in a slice of `&str`.
- `split_loot` returns two sums: the first half of the slice and the rest. The first half has `len / 2` items.

## Checks

```checks
count
    count_char("banana", 'a') == 3
    let owned = String::from("crabcake");
    count_char(&owned, 'c') == 2
    owned == "crabcake"

title
    let mut name = String::from("Ferris");
    add_title(&mut name);
    name == "Ferris the Brave"

double
    let mut nums = [1, 2, 3];
    double_all(&mut nums);
    nums == [2, 4, 6]

shout
    let s = String::from("roar");
    take_and_shout(s) == "ROAR!"

longest
    longest_len(&["a", "abc", "ab"]) == 3
    longest_len(&[]) == 0

split
    split_loot(&[1, 2, 3, 4]) == (3, 7)
    split_loot(&[1, 2, 3]) == (1, 5)
```

## Hints

- `fn count_char(text: &str, wanted: char) -> usize` and `fn add_title(name: &mut String)`
- `fn double_all(nums: &mut [i32]) { for i in 0..nums.len() { nums[i] *= 2; } }`
- `fn take_and_shout(s: String) -> String { format!("{}!", s.to_uppercase()) }` and `fn longest_len(words: &[&str]) -> usize`
- `fn split_loot(loot: &[u32]) -> (u32, u32)` can sum `&loot[..mid]` and `&loot[mid..]`.

## Solution

```diff
+fn count_char(text: &str, wanted: char) -> usize {
+    let mut count = 0;
+    for c in text.chars() {
+        if c == wanted {
+            count += 1;
+        }
+    }
+    count
+}
+
+fn add_title(name: &mut String) {
+    name.push_str(" the Brave");
+}
+
+fn double_all(nums: &mut [i32]) {
+    for i in 0..nums.len() {
+        nums[i] *= 2;
+    }
+}
+
+fn take_and_shout(s: String) -> String {
+    format!("{}!", s.to_uppercase())
+}
+
+fn longest_len(words: &[&str]) -> usize {
+    let mut longest = 0;
+    for word in words {
+        if word.len() > longest {
+            longest = word.len();
+        }
+    }
+    longest
+}
+
+fn split_loot(loot: &[u32]) -> (u32, u32) {
+    let mid = loot.len() / 2;
+    let mut sums = (0, 0);
+    for n in &loot[..mid] {
+        sums.0 += n;
+    }
+    for n in &loot[mid..] {
+        sums.1 += n;
+    }
+    sums
+}
+
 fn main() {
```

## Quiz

What does this print?

```rust
fn grow(v: &mut i32) { *v *= 3; }

let mut x = 2;
grow(&mut x);
grow(&mut x);
println!("{x}");
```

- [ ] `6`
- [x] `18`
- [ ] `2`
- [ ] nothing, it doesn't compile

Each call changes `x`: 2, 6, 18. The first borrow ends before the second one starts.
