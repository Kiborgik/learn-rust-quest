---
skill: Let chains | `&&` joins patterns and conditions in one `if`.
must: && let or if let (
---
# The Narrow Path

> The path gets narrow. You have to check several things at once.

Patterns work on lists. `..` stands for "any number of items in between":

```rust
fn describe(party: &[&str]) -> String {
    match party {
        [] => String::from("nobody"),
        [one] => format!("{one}, alone"),
        [leader, rest @ ..] => format!("{leader} and {} more", rest.len()),
    }
}

println!("{}", describe(&["Ferris", "Corro", "Gopher"]));
```

`&&` connects patterns and conditions in one `if`. This is called a **let chain**. Without it, you need several `if`s, one inside the other:

```rust
let weapon = Some("bow");
let arrows = Some(3);
if let Some(name) = weapon && let Some(n) = arrows && n > 0 {
    println!("{name} with {n} arrows");
}
```

A guard can also have a pattern:

```rust
let answer = Some("42");
let number = match answer {
    Some(text) if let Ok(n) = text.parse::<u32>() => n,
    _ => 0,
};
println!("{number}");
```

`parse` gives `Ok(number)` if the text is a number. You learn more about this in region 7.

## Task

1. `describe(path)`: an empty path is "nowhere", one place is "straight to the swamp". Longer ones are "from the swamp to the gate": the first and the last place.
2. `may_pass` is true if there is a name, the name is not empty, and there are at least 10 gold. Use one `if`.
3. `toll`: a number in the text is the toll. Any other text costs 1, no text costs 0.

## Checks

```checks
paths
    describe(&[]) == "nowhere"
    describe(&["swamp"]) == "straight to the swamp"
    describe(&["swamp", "gate"]) == "from the swamp to the gate"
    describe(&["cave", "bridge", "swamp", "inn"]) == "from the cave to the inn"

passing
    may_pass(Some("Ferris"), Some(10))
    !may_pass(Some("Ferris"), Some(9))
    !may_pass(Some(""), Some(50))
    !may_pass(None, Some(50))
    !may_pass(Some("Ferris"), None)

tolls
    toll(Some("12")) == 12
    toll(Some("crab")) == 1
    toll(None) == 0
```

## Hints

- `[first, .., last] => format!("from the {first} to the {last}")`
- `if let Some(name) = name && !name.is_empty() && let Some(gold) = gold && gold >= 10 { true } else { false }`
- `Some(text) if let Ok(n) = text.parse() => n`, then an arm for `Some(_)` and one for `None`.

## Solution

```diff
 fn describe(path: &[&str]) -> String {
     match path {
         [] => String::from("nowhere"),
         [only] => format!("straight to the {only}"),
+        [first, .., last] => format!("from the {first} to the {last}"),
@@
 fn may_pass(name: Option<&str>, gold: Option<u32>) -> bool {
-    todo!()
+    if let Some(name) = name
+        && !name.is_empty()
+        && let Some(gold) = gold
+        && gold >= 10
+    {
+        true
+    } else {
+        false
+    }
@@
 fn toll(text: Option<&str>) -> u32 {
-    todo!()
+    match text {
+        Some(text) if let Ok(n) = text.parse() => n,
+        Some(_) => 1,
+        None => 0,
+    }
```

## Quiz

Which lists fit `[first, .., last]`?

- [ ] every list
- [ ] lists with at least one item
- [x] lists with at least two items
- [ ] lists with at least three items

`..` can be empty, but `first` and `last` are two different items. A list with one item is too short.
