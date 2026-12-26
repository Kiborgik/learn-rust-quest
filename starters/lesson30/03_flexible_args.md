---
skill: Easy arguments | `impl Into<String>` to keep a text, `&str` to read it.
---
# Easy to Call

> New heroes want to join. Some send one name, and some send a list. A friendly clerk accepts both.

Write functions that are easy to call. If you don't, your users have to write `.to_string()` and `vec![...]` everywhere:

```rust
struct Menu {
    dishes: Vec<String>,
}

impl Menu {
    fn new(dishes: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Menu { dishes: dishes.into_iter().map(Into::into).collect() }
    }

    fn has(&self, dish: impl AsRef<str>) -> bool {
        self.dishes.iter().any(|d| d == dish.as_ref())
    }
}

let menu = Menu::new(["soup", "bread"]);
println!("{} {}", menu.has("soup"), menu.has(String::from("cake")));
```

| You want to | Use |
|---|---|
| **keep** the text | `impl Into<String>` |
| only **read** the text | `&str` or `impl AsRef<str>` |
| go through a list | `impl IntoIterator<Item = ...>` |

`File::open` does this, too. It accepts a `&str`, a `String` or a `PathBuf`.

Don't do this everywhere, because it makes error messages longer. Use it for functions that people call a lot.

## Task

Change the arguments, so that all calls in the tests work.

## Checks

```checks
friendly_calls
    let mut p = Party::new("Iron Crabs");
    let corro = String::from("Corro");
    p.add("Ferris");
    p.add(corro.clone());
    p.add_all(["Lumi", "Ada"]);
    p.add_all(vec![String::from("Zed")]);
    p.add_all(["x", "y"].iter().map(|s| s.to_uppercase()));
    p.len() == 7
    p.has("Lumi")
    p.has(&corro)
    p.has(String::from("X"))
    !p.has("Bob")

owned_names_too
    let p = Party::new(String::from("Moon Owls"));
    p.name() == "Moon Owls"
```

## Hints

- `new` and `add`: `impl Into<String>`, and `.into()` where you store it.
- `add_all(&mut self, heroes: impl IntoIterator<Item = impl Into<String>>)`. The loop can stay.
- `has(&self, hero: impl AsRef<str>)`, and compare with `hero.as_ref()`.

## Solution

```diff
 impl Party {
-    pub fn new(name: String) -> Party {
-        Party { name, members: Vec::new() }
+    pub fn new(name: impl Into<String>) -> Party {
+        Party { name: name.into(), members: Vec::new() }
@@
     pub fn name(&self) -> &str {
         &self.name
     }

-    pub fn add(&mut self, hero: String) {
-        self.members.push(hero);
+    pub fn add(&mut self, hero: impl Into<String>) {
+        self.members.push(hero.into());
     }

-    pub fn add_all(&mut self, heroes: Vec<String>) {
+    pub fn add_all(&mut self, heroes: impl IntoIterator<Item = impl Into<String>>) {
@@
-    pub fn has(&self, hero: &String) -> bool {
-        self.members.iter().any(|m| m == hero)
+    pub fn has(&self, hero: impl AsRef<str>) -> bool {
+        self.members.iter().any(|m| m == hero.as_ref())
```

## Quiz

You only want to **read** a text. Which argument is best?

- [ ] `String`
- [ ] `impl Into<String>`
- [x] `&str`, or `impl AsRef<str>`
- [ ] `Box<str>`

If you only read the text, you don't need to own it. The caller keeps it, and nobody has to make a copy.
