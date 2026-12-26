---
skill: Associated functions | A function without `self` belongs to the type: `Guild::new`.
must: Self::new
---
# A Guild of Your Own

> You want to start a guild. You need a name and 100 gold. A guild can have 50 members, and no more.

A function in an `impl` block can also have no `self`. It belongs to the type, not to one value. You call it with `::`, and its name is **associated function**.

```rust
struct Chest {
    coins: u32,
    locked: bool,
}

impl Chest {
    const MAX_COINS: u32 = 999;

    fn new(coins: u32) -> Self {
        Self { coins, locked: true }
    }

    fn fill(&mut self) {
        self.coins = Self::MAX_COINS;
    }
}

let mut chest = Chest::new(10);
chest.fill();
println!("{} coins, locked: {}", chest.coins, chest.locked);
```

`Self` is short for the type you are in, here `Chest`. A `const` is a value that never changes. It needs `Self` too: `Self::MAX_COINS`.

## Task

1. Fix `new`. A new guild has 1 member and 100 gold.
2. `recruit` can't find the limit. It adds a member, or returns `false` when the guild is full.
3. `founders` returns a guild called "Founders" with 3 members and the usual gold. Build on `Self::new`.

## Checks

```checks
creating
    let g = Guild::new("Crabs");
    g.name == "Crabs"
    g.members == 1
    g.gold == 100

a_full_guild_takes_nobody
    let mut g = Guild::new("Crabs");
    g.recruit()
    for _ in 0..100 {
        g.recruit();
    }
    g.members == Guild::MAX_MEMBERS
    !g.recruit()

the_founders
    let f = Guild::founders();
    f.name == "Founders"
    f.members == 3
    f.gold == 100
```

## Hints

- The field `name` is a `String`, but the parameter is a `&str`: `name: name.to_string()`
- The constant belongs to the type: `Self::MAX_MEMBERS`
- `let mut guild = Self::new("Founders"); guild.members = 3; guild`

## Solution

```diff
     fn new(name: &str) -> Guild {
-        Guild { name, members: 1, gold: 100 }
+        Guild { name: name.to_string(), members: 1, gold: 100 }
@@
     fn recruit(&mut self) -> bool {
-        if self.members >= MAX_MEMBERS {
+        if self.members >= Self::MAX_MEMBERS {
@@
     fn founders() -> Self {
-        todo!()
+        let mut guild = Self::new("Founders");
+        guild.members = 3;
+        guild
```

## Quiz

What is special about a function called `new`?

- [x] nothing, it is only a name everybody uses
- [ ] Rust calls it by itself
- [ ] it puts the value on the heap
- [ ] every struct has to have one

`new` is a normal name. You can also write `Guild::founders()` or `Guild::from_file()`.
