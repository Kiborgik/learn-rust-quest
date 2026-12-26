---
skill: Builders | Each method takes `self` and returns it, so calls form a chain.
---
# A Sword, Please

> "A sword, please." - "Which steel? Which length? Which colour? For the left hand? With your name on it?" - "...Just a sword, please."

Until now you used types that other people wrote. In this region you write types that other people **like** to use.

In Rust, arguments have no names and no default values. If a type has many settings, you can write a **builder**:

```rust
#[derive(Debug)]
struct Sword {
    steel: String,
    length: u32,
}

#[derive(Default)]
struct SwordBuilder {
    steel: Option<String>,
    length: Option<u32>,
}

impl SwordBuilder {
    fn steel(mut self, steel: impl Into<String>) -> Self {
        self.steel = Some(steel.into());
        self
    }

    fn length(mut self, cm: u32) -> Self {
        self.length = Some(cm);
        self
    }

    fn build(self) -> Result<Sword, String> {
        let steel = self.steel.ok_or("a sword needs steel")?;
        Ok(Sword { steel, length: self.length.unwrap_or(90) })
    }
}

println!("{:?}", SwordBuilder::default().steel("blue").length(70).build());
```

- Every method takes `self` and returns it. So you can write the calls in a chain.
- `build` checks if something is missing. For the rest it uses default values.
- `impl Into<String>` accepts a `&str` or a `String`.

## Task

1. You can't write the methods of `QuestBuilder` in a chain yet. Change this. And `title` should accept a `&str` or a `String`.
2. Write `build`. If there is no title, return the error "a quest needs a title". The default values are: reward 10, level 1, not repeatable.

## Checks

```checks
full_order
    let q = Quest::builder().title("Slay the slime").reward(50).min_level(3).repeatable(true).build();
    q == Ok(Quest { title: "Slay the slime".into(), reward: 50, min_level: 3, repeatable: true })

defaults
    let title = String::from("Find the cat");
    let q = Quest::builder().title(title).build().unwrap();
    (q.reward, q.min_level, q.repeatable) == (10, 1, false)

title_required
    Quest::builder().reward(5).build() == Err("a quest needs a title".to_string())
```

## Hints

- `pub fn reward(mut self, gold: u32) -> Self { self.reward = Some(gold); self }`. All four look like this.
- `main` still uses the old methods. Write a chain there, too.
- `let title = self.title.ok_or("a quest needs a title")?;`

## Solution

```diff
 impl QuestBuilder {
-    pub fn title(&mut self, title: &str) {
-        self.title = Some(title.to_string());
+    pub fn title(mut self, title: impl Into<String>) -> Self {
+        self.title = Some(title.into());
+        self
     }

-    pub fn reward(&mut self, gold: u32) {
+    pub fn reward(mut self, gold: u32) -> Self {
         self.reward = Some(gold);
+        self
     }

-    pub fn min_level(&mut self, level: u32) {
+    pub fn min_level(mut self, level: u32) -> Self {
         self.min_level = Some(level);
+        self
     }

-    pub fn repeatable(&mut self, yes: bool) {
+    pub fn repeatable(mut self, yes: bool) -> Self {
         self.repeatable = yes;
+        self
@@
     pub fn build(self) -> Result<Quest, String> {
-        todo!()
+        Ok(Quest {
+            title: self.title.ok_or("a quest needs a title")?,
+            reward: self.reward.unwrap_or(10),
+            min_level: self.min_level.unwrap_or(1),
+            repeatable: self.repeatable,
+        })
@@
 fn main() {
-    let mut b = Quest::builder();
-    b.title("Slay the slime");
-    println!("{:?}", b.build());
+    println!("{:?}", Quest::builder().title("Slay the slime").build());
```

## Quiz

Why does each method of a builder take `self` and return `Self`?

- [ ] it's faster
- [x] so that you can write the calls in a chain
- [ ] `&mut self` isn't allowed in a builder
- [ ] so that the builder is `Copy`

Each call gets the builder from the call before. At the end, `build` takes its values and makes the quest.
