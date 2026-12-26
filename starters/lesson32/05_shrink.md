---
skill: Shrinking a bug | Make the input smaller until only the bug is left.
---
# Make It Smaller

> A customer sends you a text with 4,000 lines. "Your program crashes with this," he writes. Only one letter in it is the problem.

With a big input, it is hard to find a bug. So make the input **smaller** first:

1. Remove a part of it.
2. If the program still breaks, you don't need this part.
3. If it works now, put the part back and try the next one.
4. At the end, you only have the parts that cause the bug.

This works with input, with code and with settings. `git bisect` does it with your commits and finds the one with the bug.

Now you have a very small example. It shows you the reason, and you can use it as a test.

```rust
let letters: Vec<char> = "rust".chars().collect();
let without_u: String = letters.iter().enumerate().filter(|(i, _)| *i != 1).map(|(_, c)| c).collect();
println!("{without_u}");
```

## Task

Let the computer do this work. `shrink` gets an input that breaks a program, and a function `breaks`. Try to remove every letter, one after the other. If the text still breaks, the letter stays out. If not, put it back. Return the text that is left.

## Checks

```checks
one_evil_letter
    shrink("Straße nach Rom", |text| text.contains('ß')) == "ß"

two_that_only_work_together
    let breaks = |text: &str| text.contains('<') && text.contains('>');
    shrink("the price is <b>7 gold</b>, sir", breaks) == "<>"

too_long
    shrink("a very long name", |text| text.chars().count() > 4).chars().count() == 5

in_the_right_order
    let breaks = |text: &str| text.find("x").is_some_and(|x| text[x..].contains("yy"));
    shrink("ay x by yy c yyy", breaks) == "xyy"

already_small
    shrink("!", |text| text.contains('!')) == "!"
```

## Hints

- Work with letters: `let mut letters: Vec<char> = input.chars().collect();`
- `let mut i = 0; while i < letters.len() { ... }`
- Make a copy without letter `i`: `let mut fewer = letters.clone(); fewer.remove(i);`
- `if breaks(&fewer.iter().collect::<String>()) { letters = fewer; } else { i += 1; }`

## Solution

```diff
 fn shrink(input: &str, breaks: fn(&str) -> bool) -> String {
-    todo!()
+    let mut letters: Vec<char> = input.chars().collect();
+    let mut i = 0;
+    while i < letters.len() {
+        let mut fewer = letters.clone();
+        fewer.remove(i);
+        if breaks(&fewer.iter().collect::<String>()) {
+            letters = fewer;
+        } else {
+            i += 1;
+        }
+    }
+    letters.into_iter().collect()
```

## Quiz

You fixed the bug. What do you do with the small example?

- [ ] throw it away, the bug is fixed
- [x] turn it into a test, so that you see it if the bug comes back
- [ ] send it to the customer
- [ ] write it into a comment

Old bugs often come back when somebody changes the code. With a test, you see it at once.
