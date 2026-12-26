---
skill: Slices | A slice looks at a part of a list and copies nothing.
golden: without .clone()
---
# Slicing the Map

> The treasure map is very big. With a magic window you look at only the part you need.

A **slice** is a reference to a part of a list or a text. Rust copies nothing.

```rust
let text = String::from("hello world");
let word: &str = &text[0..5];
let loot = [10, 20, 30, 40];
let middle: &[i32] = &loot[1..3];
println!("{word} {middle:?} {}", middle.len());
```

- `&text[6..]` goes to the end, `&text[..]` is everything.
- A parameter `&[i32]` takes arrays of any length, and slices of them.
- Positions in text are **bytes**. `é` has two bytes and `🦀` has four. If you cut in the middle of a character, the program panics. `text.floor_char_boundary(10)` gives you a safe position: 10, or a bit less.

A slice is a borrow. So the owner can't change while you use the slice:

```rust,compile_fail
let mut text = String::from("hello world");
let word = &text[0..5];
text.clear();
println!("{word}");
```

In this quest, `as_bytes()` gives the text as numbers, and `b' '` is the number of a space.

## Task

1. `first_word` also returns the space. Fix it.
2. `middle` returns everything except the first and the last item. There are always at least two.
3. `sum` adds up all numbers in a slice.
4. `keep_first_word` reads text that was just deleted. Return a `String` that you own.

## Checks

```checks
first
    first_word("treasure map") == "treasure"
    first_word("X") == "X"

middles
    middle(&[1, 2, 3, 4, 5]) == &[2, 3, 4]
    middle(&[7, 8]) == &[] as &[i32]

sums
    let loot = [10, 20, 30, 40];
    sum(&loot) == 100
    sum(&loot[1..3]) == 50
    sum(&[]) == 0

keeping
    keep_first_word() == "hello"
```

## Hints

- `&s[0..i]` stops **before** the space at position `i`.
- `&items[1..items.len() - 1]`
- `let mut total = 0; for n in numbers { total += n; } total`
- Copy the word before you clear: `let word = first_word(&s).to_string();`

## Solution

```diff
 fn first_word(s: &str) -> &str {
     let bytes = s.as_bytes();
     for i in 0..bytes.len() {
         if bytes[i] == b' ' {
-            return &s[0..i + 1];
+            return &s[0..i];
@@
 fn middle(items: &[i32]) -> &[i32] {
-    todo!()
+    &items[1..items.len() - 1]
@@
 fn sum(numbers: &[u32]) -> u32 {
-    todo!()
+    let mut total = 0;
+    for n in numbers {
+        total += n;
+    }
+    total
@@
 fn keep_first_word() -> String {
     let mut s = String::from("hello world");
-    let word = first_word(&s);
+    let word = first_word(&s).to_string();
     s.clear();
-    word.to_string()
+    word
```

## Quiz

What does this print?

```rust
let a = [1, 2, 3, 4, 5];
let s = &a[1..4];
println!("{} {}", s.len(), s[0]);
```

- [x] `3 2`
- [ ] `4 1`
- [ ] `3 1`
- [ ] `4 2`

The slice has the positions 1, 2 and 3 of the array. In the slice, counting starts at 0 again, so `s[0]` is 2.
