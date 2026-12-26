---
skill: No needless clones | A function that only reads should borrow.
fight: tests stones
ban: .clone(), .to_string(), .to_owned(), String::from(&
---
# The Borrow Golem

> A golem is a monster made of stones. Each `.clone()` in this file is one of its stones.

```art
           _____________
          |   _     _   |
          |  [o]   [o]  |
          |     ___     |
     _____|____|___|____|_____
    |     |             |     |
    |  C  |   C L O N   |  E  |
    |_____|             |_____|
    |     |_____________|     |
    |__|  |      |      |  |__|
          |  C   |   E  |
          |______|______|
```

The code works, and all tests pass. But it copies text again and again, and it doesn't have to.

Remove every stone. Change the helper functions so that they **borrow**. Then you can remove the `.clone()` in the call. The HP bar shows how many stones are left.

## Task

Remove every `.clone()`. The result has to stay the same. You may change every function. `.to_string()`, `.to_owned()` and `String::from(&...)` count as stones, too.

## Checks

```checks
the_text_stays_the_same
    let hero = String::from("Ferris");
    let weapon = String::from("Rusty Blade");
    chronicle(&hero, &weapon) == "Ferris the Brave\n5 runes\na long blade\n"

a_short_blade
    let hero = String::from("Corro the Crab");
    let weapon = String::from("Dirk");
    chronicle(&hero, &weapon) == "Corro the Crab the Brave\n5 runes\n"
```

## Hints

- Start small: `fn vowels(text: &str) -> usize`, then call it with `vowels(hero)`.
- `crown` makes new text anyway. `format!("{name} the Brave")` needs no copy.
- `carve` can write into the text itself: `fn carve(stone: &mut String, line: &str)`. Call it with `carve(&mut stone, "a long blade")`.
- `format!` gives a `String`. Borrow it: `carve(&mut stone, &format!("{runes} runes"));`

## Solution

```diff
-fn vowels(text: String) -> usize {
+fn vowels(text: &str) -> usize {
@@
-fn is_longer(text: String, other: String) -> bool {
+fn is_longer(text: &str, other: &str) -> bool {
@@
-fn crown(name: String) -> String {
-    let mut crowned = name.clone();
-    crowned.push_str(" the Brave");
-    crowned
+fn crown(name: &str) -> String {
+    format!("{name} the Brave")
 }

-fn carve(stone: String, line: String) -> String {
-    let mut carved = stone.clone();
-    carved.push_str(&line);
-    carved.push('\n');
-    carved
+fn carve(stone: &mut String, line: &str) {
+    stone.push_str(line);
+    stone.push('\n');
 }

-fn chronicle(hero: &String, weapon: &String) -> String {
+fn chronicle(hero: &str, weapon: &str) -> String {
     let mut stone = String::new();
-    stone = carve(stone.clone(), crown(hero.clone()));
-    let runes = vowels(hero.clone()) + vowels(weapon.clone());
-    stone = carve(stone.clone(), format!("{runes} runes"));
-    if is_longer(weapon.clone(), hero.clone()) {
-        stone = carve(stone.clone(), String::from("a long blade"));
+    carve(&mut stone, &crown(hero));
+    let runes = vowels(hero) + vowels(weapon);
+    carve(&mut stone, &format!("{runes} runes"));
+    if is_longer(weapon, hero) {
+        carve(&mut stone, "a long blade");
```

## Quiz

You delete a `.clone()` and now a value is "used after move". What is usually the best fix?

- [ ] put the `.clone()` back
- [x] let the function borrow the value
- [ ] make the variable `mut`
- [ ] move the function into `main`

If a function only reads a value, it doesn't need to own it. A `&` costs almost nothing. A copy costs time and memory.

## Victory

A `.clone()` is not always bad. One copy at the start of a program is fine. Many copies in a loop make it slow.
