---
skill: Reading signatures | The body tells you which bounds a function needs.
fight: errors riddles
---
# The Sphinx

> "My code is correct," says the Sphinx. "But I left out some parts. Find them, or you stay here."

```art
                 ______
               .'      '.
              /  /\  /\  \
             |   -.  .-   |
             | |   /\   | |
             |_|  \__/  |_|____________
              |\________/|             \
              | |      | |              \
              | |  ||  | |               |
              | |  ||  | |   _________   |
         _____| |__||__| |__|         |__|__
        |_____|_________|___|_________|_____|
```

This fight is different. All function **bodies** are correct, so don't change them. The parts around them are missing: associated types, constants, bounds and parameters.

Read what a body does, and ask: what does this function need, so that it compiles?

## Task

- A `Monster` can be shown with `{:?}`, has a `Loot` type and a `DANGER`. A slime is danger 1 and drops `u32`. A dragon is danger 50 and drops a `Hoard`.
- `Hoard + Hoard` needs a result type.
- `hunt` works on every iterator over references to monsters.
- `total_danger` and `richest` work for one kind of monster at a time. For `richest`, the loot has to be something you can compare.

## Checks

```checks
fn smaug() -> Dragon {
    Dragon { name: "Smaug".into() }
}

monsters
    Slime { hp: 55 }.drop_loot() == 5
    smaug().drop_loot() == Hoard(vec!["Smaug's scale".into(), "gold".into()])
    (Slime::DANGER, <Dragon as Monster>::DANGER) == (1, 50)

threats
    Slime { hp: 3 }.threat() == "Slime { hp: 3 }: danger 1"
    smaug().threat() == "Dragon { name: \"Smaug\" }: danger 50"

hoards
    let more = Hoard(vec!["crown".into()]) + smaug().drop_loot();
    more.0.len() == 3

totals
    total_danger(&[smaug(), smaug()]) == 100
    total_danger::<Slime>(&[]) == 0

riches
    richest(&[Slime { hp: 5 }, Slime { hp: 90 }, Slime { hp: 20 }]).map(|slime| slime.hp) == Some(90)

the_hunt
    [Slime { hp: 1 }, Slime { hp: 2 }].iter().hunt() == "Slime { hp: 1 }: danger 1, Slime { hp: 2 }: danger 1"
    [smaug()].iter().hunt() == smaug().threat()
```

## Hints

- `trait Monster: Debug { type Loot; const DANGER: u32; ... }`. Then each `impl` fills in both.
- `type Output = Hoard;` and `fn total_danger<M: Monster>(monsters: &[M]) -> u32`
- `fn richest<M: Monster<Loot: Ord>>(monsters: &[M]) -> Option<&M>`. This is a bound inside of a bound.
- `impl<'a, M: Monster + 'a, I: Iterator<Item = &'a M>> Hunt for I {`

## Solution

```diff
 struct Hoard(Vec<String>);

-trait Monster {
+trait Monster: Debug {
+    type Loot;
+    const DANGER: u32;
+
@@
 impl Monster for Slime {
+    type Loot = u32;
+    const DANGER: u32 = 1;
+
@@
 impl Monster for Dragon {
+    type Loot = Hoard;
+    const DANGER: u32 = 50;
+
@@
 impl Add for Hoard {
+    type Output = Hoard;
+
@@
     fn hunt(self) -> String;
 }

-impl Hunt for Iterator {
+impl<'a, M: Monster + 'a, I: Iterator<Item = &'a M>> Hunt for I {
@@
     fn hunt(self) -> String {
         self.map(|monster| monster.threat()).collect::<Vec<_>>().join(", ")
     }
 }

-fn total_danger(monsters: &[M]) -> u32 {
+fn total_danger<M: Monster>(monsters: &[M]) -> u32 {
@@
-fn richest(monsters: &[M]) -> Option<&M> {
+fn richest<M: Monster<Loot: Ord>>(monsters: &[M]) -> Option<&M> {
```

## Quiz

You are in a function with `<M: Monster>`. How do you read the constant `DANGER`?

- [ ] `monster.DANGER`
- [x] `M::DANGER`
- [ ] `DANGER`
- [ ] `Monster.DANGER`

The constant belongs to the type, not to one monster. So you don't need a monster to read it.
