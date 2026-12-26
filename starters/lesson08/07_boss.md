---
skill: Code against a trait | A fight that knows only the trait works with every bot.
fight: score 300 wards
uses: archmage.rs
---
# The Archmage

> "I don't fight with you," says the Archmage. "I fight with your code."

```art
                  /\
                 /  \
                / *  \
               /   *  \
              /________\
               | o  o |          .  *
               |  __  |       *   \ /
              /|\\__//|\        --(O)--
             / | \\// | \        / \
            /  |      |  \______/
           /   |  /\  |
              /  /  \  \
             /__/    \__\
```

You write a **bot**: a type with the trait `Duelist`. In every turn, the game asks your bot for one move.

All rules are in the file `archmage.rs`. Read it first. What happens when he glows? How much mana does a fireball cost? How much damage does it do?

`Brawler` is a first try. He only hits. The HP bar shows how much HP the Archmage has at the end.

## Task

Write your own `Duelist` and return it from `champion`. Beat the Archmage. Don't change the rules.

## Checks

```checks
the_fight
    let mut champion = champion();
    println!("{} fights.", champion.name());
    HP: duel(champion.as_mut())
```

## Hints

- `struct Mage;` and `impl Duelist for Mage { ... }`, then `Box::new(Mage)` in `champion`.
- If `view.foe_glows` is `true`, the next hit does 40 damage. `Move::Shield` stops it.
- A strike does 10 damage. A fireball does 45 and costs 3 mana. One turn of rest gives 2 mana. Which one is better?
- `if view.foe_glows { Move::Shield } else if view.mana >= 3 { Move::Fireball } else { ... }`

## Solution

```diff
 mod archmage;

 use archmage::{Duelist, Move, View, duel};

-struct Brawler;
+struct Mage;

-impl Duelist for Brawler {
+impl Duelist for Mage {
     fn name(&self) -> String {
-        String::from("Brawler")
+        String::from("Mage")
     }

-    fn next_move(&mut self, _view: &View) -> Move {
-        Move::Strike
+    fn next_move(&mut self, view: &View) -> Move {
+        if view.foe_glows {
+            Move::Shield
+        } else if view.mana >= 3 {
+            Move::Fireball
+        } else {
+            Move::Rest
+        }
@@
 fn champion() -> Box<dyn Duelist> {
-    Box::new(Brawler)
+    Box::new(Mage)
```

## Quiz

`duel` takes a `&mut dyn Duelist`. What does it know about your bot?

- [ ] its real type and all its fields
- [x] only what the trait promises: a name and a next move
- [ ] only its size
- [ ] everything, but only in debug builds

The code of the fight is older than your bot. It still works, because it uses only the trait.

## Victory

Good bot! Can you win with more HP? Or write a second bot and compare the two.
