---
skill: Bugs that can't compile | The best check is a type that can't be wrong.
fight: tests burglars
---
# The Grand Architect

> The architect looks at your castle. "Everything works," she says. "And that is the problem. The burglars can get in, too."

```art
          _________________________________________
         |   .    .    .    .    .    .    .    .  |
         |        _|_|_|_           _|_|_|_        |
         |   .   |  ___  |    .    |  ___  |   .   |
         |       | |   | |_________| |   | |       |
         |   .   | |___| |   ___   | |___| |   .   |
         |       |       |  |   |  |       |       |
         |   .   |_______|__|   |__|_______|   .   |
         |       <------------ 40 ------------>    |
         |   .    .    .    .    .    .    .    .  |
         |__________________________________   .   |
              /\                            \______|
             /  \         "Is that a door,
            / /\ \         or a hole in the wall?"
           /_/  \_\
```

Open `src/visitors.md`. Four **guests** and six **burglars** come to your castle. Each of them is a small piece of Rust code.

The code of the guests has to work. The code of the burglars must **not compile**. A panic is not enough. Every burglar who gets in is one HP, and also every guest who can't get in.

You can do this in your own projects, too: an example in the docs with `compile_fail` is a test. It passes if the code doesn't compile.

## Task

Change `src/lib.rs`, until no burglar can get in.

- `build` only exists if the plan has a name.
- `donate` only accepts `Gold`, and no plain number.
- From outside, nobody can change the fields.
- A castle is at peace **or** at war. Only a castle at peace has `feast` and `start_war`. Only a castle at war has `make_peace`. After `start_war`, you can't use the old castle anymore.

At the end you don't need the `assert!`s in the code anymore. Remove them.

## Hints

- Start with two easy burglars: remove `pub` from the fields, and let `donate` take a `Gold`.
- Write a type for each state: `pub struct Peace; pub struct War;` and `pub struct Castle<State> { ..., state: PhantomData<State> }`. `feast` and `start_war` go into `impl Castle<Peace>`. `start_war` takes `self`, because it changes the state.
- `impl<State> Castle<State> { ... }` is for methods that always work, like `name` and `towers`. But write `plan` into `impl Castle<Peace>`: `pub fn plan() -> Plan<Nameless> { ... }`
- Do the same with the plan: `name` turns a `Plan<Nameless>` into a `Plan<Named>`. `tower` works for both. Only `Plan<Named>` has `build`.

## Solution

```diff src/lib.rs
+use std::marker::PhantomData;
+
 #[cfg(doctest)]
@@
-#[derive(Debug, Clone, Default)]
-pub struct Plan {
-    pub name: String,
-    pub towers: Vec<String>,
-}
-
-#[derive(Debug, Clone)]
-pub struct Castle {
-    pub name: String,
-    pub towers: Vec<String>,
-    pub gold: u32,
-    pub at_war: bool,
-}
-
-impl Plan {
-    pub fn name(mut self, name: impl Into<String>) -> Plan {
-        self.name = name.into();
-        self
-    }
-
-    pub fn tower(mut self, tower: impl Into<String>) -> Plan {
-        self.towers.push(tower.into());
-        self
-    }
-
-    pub fn build(self) -> Castle {
-        assert!(!self.name.is_empty(), "a castle needs a name");
-        Castle { name: self.name, towers: self.towers, gold: 0, at_war: false }
-    }
-}
-
-impl Castle {
-    pub fn plan() -> Plan {
-        Plan::default()
-    }
+#[derive(Debug, Clone)]
+pub struct Nameless;
+#[derive(Debug, Clone)]
+pub struct Named;
+#[derive(Debug, Clone)]
+pub struct Peace;
+#[derive(Debug, Clone)]
+pub struct War;
+
+#[derive(Debug, Clone)]
+pub struct Plan<State> {
+    name: String,
+    towers: Vec<String>,
+    state: PhantomData<State>,
+}
+
+#[derive(Debug, Clone)]
+pub struct Castle<State> {
+    name: String,
+    towers: Vec<String>,
+    gold: u32,
+    state: PhantomData<State>,
+}
+
+impl<State> Plan<State> {
+    pub fn name(self, name: impl Into<String>) -> Plan<Named> {
+        Plan { name: name.into(), towers: self.towers, state: PhantomData }
+    }
+
+    pub fn tower(mut self, tower: impl Into<String>) -> Self {
+        self.towers.push(tower.into());
+        self
+    }
+}
+
+impl Plan<Named> {
+    pub fn build(self) -> Castle<Peace> {
+        Castle { name: self.name, towers: self.towers, gold: 0, state: PhantomData }
+    }
+}
+
+impl<State> Castle<State> {
+    fn into_state<Next>(self) -> Castle<Next> {
+        Castle { name: self.name, towers: self.towers, gold: self.gold, state: PhantomData }
+    }
@@
-    pub fn donate(&mut self, gold: impl Into<u32>) -> Gold {
-        self.gold += gold.into();
-        Gold(self.gold)
-    }
-
-    pub fn start_war(&self) -> Castle {
-        assert!(!self.at_war, "one war at a time");
-        Castle { at_war: true, ..self.clone() }
-    }
-
-    pub fn make_peace(&self) -> Castle {
-        Castle { at_war: false, ..self.clone() }
-    }
-
-    pub fn feast(&self) -> String {
-        assert!(!self.at_war, "a feast in the middle of a war");
-        format!("music in {}", self.name)
-    }
-}
+    pub fn donate(&mut self, gold: Gold) -> Gold {
+        self.gold += gold.0;
+        Gold(self.gold)
+    }
+}
+
+impl Castle<Peace> {
+    pub fn plan() -> Plan<Nameless> {
+        Plan { name: String::new(), towers: Vec::new(), state: PhantomData }
+    }
+
+    pub fn start_war(self) -> Castle<War> {
+        self.into_state()
+    }
+
+    pub fn feast(&self) -> String {
+        format!("music in {}", self.name)
+    }
+}
+
+impl Castle<War> {
+    pub fn make_peace(self) -> Castle<Peace> {
+        self.into_state()
+    }
+}
```

## Quiz

Somebody calls your function in a wrong way. What is the best way to stop this? Sort from best to worst.

- [ ] panic, `Result`, it doesn't compile
- [x] it doesn't compile, `Result`, panic
- [ ] `Result`, panic, it doesn't compile
- [ ] all three are the same

If the code doesn't compile, you see the mistake at once, and your users never see it.
