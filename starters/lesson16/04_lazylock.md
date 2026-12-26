---
skill: LazyLock | A `LazyLock` builds its value once, at the first use.
crates: regex
---
# Build It Once

> A beginner makes the same tool again for every job. An expert makes it once and keeps it.

It takes time to build a `Regex`. If a function does this a million times, your program is slow.

A `static` would be a good place for it. But Rust can't run `Regex::new` while it compiles:

```rust,compile_fail
use regex::Regex;

static NUMBER: Regex = Regex::new(r"\d+").unwrap();
```

A `LazyLock` builds the value **once**, when your program uses it for the first time. Then it keeps the value:

```rust
use regex::Regex;
use std::sync::LazyLock;

static NUMBER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\d+").unwrap());

fn has_number(text: &str) -> bool {
    NUMBER.is_match(text)
}
# fn main() {
println!("{} {}", has_number("room 7"), has_number("nowhere"));
# }
```

You use it as if it were the `Regex` itself.

## Task

1. Make `CALL` lazy. It finds spell calls: a word with a `!`, like "fireball!".
2. `count_calls` counts them in a text.

## Checks

```checks
calls
    is_call("fireball!")
    !is_call("fireball")
    count_calls("shield! then heal! and wait. zap!") == 3
    count_calls("quiet") == 0
```

## Hints

- `use std::sync::LazyLock;`
- `static CALL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b[a-z]+!").unwrap());`
- `CALL.find_iter(text).count()`

## Solution

```diff src/lib.rs
 use regex::Regex;
+use std::sync::LazyLock;

-static CALL: Regex = Regex::new(r"\b[a-z]+!").unwrap();
+static CALL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b[a-z]+!").unwrap());
@@
 pub fn count_calls(text: &str) -> usize {
-    todo!()
+    CALL.find_iter(text).count()
```

## Quiz

When does the closure in `LazyLock::new` run?

- [ ] while the program is built
- [ ] when the program starts
- [x] when somebody uses the value for the first time
- [ ] every time somebody uses it

It runs only once, also if ten threads need the value at the same time. The other nine wait.
