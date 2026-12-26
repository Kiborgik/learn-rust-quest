---
skill: The question mark | `?` takes the value, or returns the error to the caller.
---
# The Question Mark

> There is one sign on the wall of the fortress: `?`. It saves you a lot of `match`es.

Very often you want this: take the value, or return the error. The `?` does exactly that:

```rust
use std::num::ParseIntError;

fn add(a: &str, b: &str) -> Result<u32, ParseIntError> {
    let a = a.parse::<u32>()?;
    let b = b.parse::<u32>()?;
    Ok(a + b)
}

println!("{:?} {}", add("1", "2"), add("1", "x").is_err());
```

If there is an `Err`, the function stops there and returns the error.

It works for `Option` as well, in a function that returns an `Option`:

```rust
fn initial(text: &str) -> Option<char> {
    let c = text.chars().next()?;
    Some(c.to_ascii_uppercase())
}

println!("{:?} {:?}", initial("crab"), initial(""));
```

`"str=5".split_once('=')` gives `Some(("str", "5"))`: the two parts around the first `=`.

## Task

1. `total_damage("12,30")` adds two numbers. Two `?` are missing.
2. `stat_sum("str=5 dex=7")` adds all values, here 12. If a value is not a number, return that error.
3. `last_word_len` is the length of the last word, or `None` if there is no word.

## Checks

```checks
damage
    total_damage("12,30") == Ok(42)
    total_damage(" 1 , 2 ") == Ok(3)
    total_damage("1,x").is_err()

stats
    stat_sum("str=5 dex=7") == Ok(12)
    stat_sum("str=5 dex=7 int=10") == Ok(22)
    stat_sum("") == Ok(0)
    let err = stat_sum("str=5 dex=lots").unwrap_err();
    err.to_string() == "invalid digit found in string"

last_words
    last_word_len("go west") == Some(4)
    last_word_len("   ") == None
```

## Hints

- `let a: u32 = a.trim().parse()?;`
- `for pair in stats.split_whitespace() { let (_, value) = pair.split_once('=').unwrap(); total += value.parse::<u32>()?; }` and then `Ok(total)`.
- `let last = text.split_whitespace().last()?; Some(last.len())`

## Solution

```diff
 fn total_damage(input: &str) -> Result<u32, ParseIntError> {
     let (a, b) = input.split_once(',').unwrap();
-    let a: u32 = a.trim().parse();
-    let b: u32 = b.trim().parse();
+    let a: u32 = a.trim().parse()?;
+    let b: u32 = b.trim().parse()?;
@@
 fn stat_sum(stats: &str) -> Result<u32, ParseIntError> {
-    todo!()
+    let mut total = 0;
+    for pair in stats.split_whitespace() {
+        let (_, value) = pair.split_once('=').unwrap();
+        total += value.parse::<u32>()?;
+    }
+    Ok(total)
@@
 fn last_word_len(text: &str) -> Option<usize> {
-    todo!()
+    let last = text.split_whitespace().last()?;
+    Some(last.len())
```

## Quiz

Where can you write `s.parse::<u32>()?`

- [ ] in any function
- [ ] only in `main`
- [ ] in a function that returns `Option<u32>`
- [x] in a function that returns `Result<u32, ParseIntError>`

`?` returns the error, so the function needs a return type for that error. In a function that returns an `Option`, `?` only works with an `Option`.
