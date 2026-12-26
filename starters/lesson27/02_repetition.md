---
skill: Repetitions | `$( ... ),*` fits any number of things with commas.
---
# Many Voices

> A macro with one argument is easy. Now you want a macro that takes as many as you like.

`vec![1, 2, 3]` takes any number of values. Your macro can do this, too:

```rust
macro_rules! shout_all {
    ($($word:expr),* $(,)?) => {
        vec![$( $word.to_uppercase() ),*]
    };
}

println!("{:?}", shout_all!("hey", "you",));
```

| In the pattern | Fits |
|---|---|
| `$( ... ),*` | any number, with commas between |
| `$( ... ),+` | at least one |
| `$( ... )?` | one or none |
| `$(,)?` | maybe a comma at the end |

On the right side, `$( ... ),*` writes its content once for each match.

Rust tries the rules from top to bottom and uses the first one that fits. A rule can also call the macro again with the rest: `shout_all!($($rest),+)`.

## Task

1. `hashmap!` doesn't accept a comma at the end. Allow it.
2. `max_of!` takes one value. It should take as many as you like. It also has to work for numbers like `2.5`. So use `>`, and not `.max()`.

## Checks

```checks
maps
    let prices = hashmap! {
        "sword" => 50,
        "shield" => 30,
        "potion" => 5,
    };
    prices.len() == 3
    prices["shield"] == 30
    let empty: HashMap<&str, u32> = hashmap! {};
    empty.is_empty()

maxes
    max_of!(7) == 7
    max_of!(3, 9, 2) == 9
    max_of!(1, 2, 3, 4, 5, 4, 3) == 5
    max_of!(0.5, 2.5, 1.0) == 2.5
```

## Hints

- `($($key:expr => $value:expr),* $(,)?)`
- A second rule for `max_of!`: `($x:expr, $($rest:expr),+) => {{ ... }};`
- In it: `let a = $x; let b = max_of!($($rest),+); if a > b { a } else { b }`

## Solution

```diff
 macro_rules! hashmap {
-    ($($key:expr => $value:expr),*) => {
+    ($($key:expr => $value:expr),* $(,)?) => {
@@ macro_rules! max_of
     };
+    ($x:expr, $($rest:expr),+) => {{
+        let a = $x;
+        let b = max_of!($($rest),+);
+        if a > b { a } else { b }
+    }};
 }

 fn main() {
```

## Quiz

What does `$( ... ),+` match?

- [ ] exactly one thing
- [ ] any number, also none
- [x] one or more, with commas between them
- [ ] a comma at the end

`*` means any number, `+` at least one, `?` at most one. It is the same in a regex.
