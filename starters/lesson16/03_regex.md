---
skill: Regex | A pattern like `\d+` describes what a text looks like.
crates: regex
---
# Find It with a Pattern

> A text has dice rolls in it: 2d6, 1d20, 10d100. With a pattern you can find all of them.

A **regex** describes what a text looks like. The name is short for "regular expression":

```rust
use regex::Regex;

let time = Regex::new(r"(\d\d):(\d\d)").unwrap();
let found = time.captures("the gate closes at 23:45").unwrap();
println!("{} {} {}", &found[0], &found[1], &found[2]);
for hit in time.find_iter("08:00 or 09:30") {
    println!("{}", hit.as_str());
}
```

`[0]` is the whole match, `[1]` and `[2]` are the parts in `( )`.

| You write | It fits |
|---|---|
| `\d` | a digit |
| `\w` | a letter, a digit or `_` |
| `+` | the thing before it, once or more |
| `?` | the thing before it, or nothing |
| `\(` | a real bracket |

Write patterns as **raw** text, `r"..."`. There a `\` is just a `\`.

## Task

1. `first_dice` reads "2d6", but not "12d20". Fix only the pattern.
2. `all_dice` returns every dice roll in the text, in order.

## Checks

```checks
first
    first_dice("roll 2d6 now") == Some((2, 6))
    first_dice("then 12d20!") == Some((12, 20))
    first_dice("no dice") == None

all
    all_dice("1d4 and 3d8, then 10d100") == vec!["1d4", "3d8", "10d100"]
    all_dice("nothing").is_empty()
```

## Hints

- `\d` is exactly one digit. You want one **or more**.
- `r"(\d+)d(\d+)"`
- `re.find_iter(text).map(|hit| hit.as_str().to_string()).collect()`

## Solution

```diff src/lib.rs
 pub fn first_dice(text: &str) -> Option<(u32, u32)> {
-    let re = Regex::new(r"(\d)d(\d)").unwrap();
+    let re = Regex::new(r"(\d+)d(\d+)").unwrap();
@@
 pub fn all_dice(text: &str) -> Vec<String> {
-    todo!()
+    let re = Regex::new(r"\d+d\d+").unwrap();
+    re.find_iter(text).map(|hit| hit.as_str().to_string()).collect()
```

## Quiz

Why `r"\d+"` and not `"\d+"`?

- [ ] raw text is faster
- [x] in normal text, `\` starts an escape like `\n`, and `\d` is not one
- [ ] `Regex::new` only takes raw text
- [ ] it turns on Unicode

In normal quotes you have to write `"\\d+"`. Raw text is easier to read.
