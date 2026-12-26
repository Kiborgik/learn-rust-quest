---
skill: extract_if | `extract_if` takes out all items that fit.
package: dungeon
stage: 5
open: src/things.rs
uses: levels.rs
---
# Things to Find

> Why should a hero go into your dungeon? For the gold! You put gold, potions and keys on the floor, and you lock some doors.

The hero picks up everything from one place. So you have to take some items out of a list. `extract_if` does this: it removes all items that match, and returns them:

```rust
let mut shelf = vec![(1, "gold"), (2, "key"), (1, "potion")];
let mine: Vec<_> = shelf.extract_if(.., |(place, _)| *place == 1).collect();
println!("{mine:?} {shelf:?}");
```

```output
[(1, "gold"), (1, "potion")] [(2, "key")]
```

The `..` means the whole list.

## Task

Write three functions in `src/things.rs`:

- `pick_up`: the hero takes all things from the current place. `Gold(7)` is 7 gold.
- `drink`: a potion gives the hero `SIP` hit points, but never more than `FULL_HP` in total. Then return `true`. Without a potion, nothing happens, and you return `false`.
- `open_door`: with a key, the door becomes floor, and the hero has one key less. Then return `true`. Without a key, return `false`.

In `src/game.rs`, change `walk`: after each step, call `pick_up`. If there is a door, call `open_door`. The hero doesn't move then, but if the door opens, time passes.

## Checks

```checks
mod levels;

use levels::level;
use map::{EAST, Tile};
use things::{drink, pick_up};

picking_up
    let mut game = level("######\n#@$k!#\n######");
    game.walk(EAST) && game.walk(EAST) && game.walk(EAST)
    (game.hero.gold, game.hero.keys, game.hero.potions) == (10, 1, 1)
    game.things.is_empty()

everything_in_one_place
    let mut game = level("#@!#");
    let here = game.hero.place;
    game.things.extend([(here, things::Thing::Gold(5)), (here, things::Thing::Gold(7))]);
    pick_up(&mut game);
    (game.hero.gold, game.hero.potions, game.things.len()) == (12, 0, 1)

a_potion_heals
    let mut game = level("#@.#");
    (game.hero.hp, game.hero.potions) = (5, 2);
    drink(&mut game)
    (game.hero.hp, game.hero.potions) == (13, 1)
    drink(&mut game)
    (game.hero.hp, game.hero.potions) == (20, 0)
    !drink(&mut game)

locked
    let mut game = level("######\n#@+.>#\n######");
    !game.walk(EAST)
    game.hero.place == (1, 1)

unlocked
    let mut game = level("######\n#@+.>#\n######");
    game.hero.keys = 2;
    game.walk(EAST)
    (game.hero.place, game.hero.keys, game.map.tile((2, 1))) == ((1, 1), 1, Tile::Floor)
    game.walk(EAST)
    game.hero.place == (2, 1)

the_crown
    let mut game = level("#@*#");
    game.walk(EAST)
    game.hero.crown
```

## Hints

- `let here = game.hero.place;` and `let found: Vec<_> = game.things.extract_if(.., |(place, _)| *place == here).collect();`
- Then use a `match` for each thing: `Thing::Gold(amount) => game.hero.gold += amount`. For the log: `game.say(format!("You find {}.", thing.name()))`
- `let Some(potions) = game.hero.potions.checked_sub(1) else { return false; };`
- In `walk`: `Tile::Door => open_door(self, next)`

## Solution

```diff src/things.rs
-use crate::game::Game;
-use crate::map::Place;
+use crate::game::{FULL_HP, Game};
+use crate::map::{Place, Tile};
@@
 pub fn pick_up(game: &mut Game) {
-    todo!()
+    let here = game.hero.place;
+    let found: Vec<_> = game.things.extract_if(.., |(place, _)| *place == here).collect();
+    for (_, thing) in found {
+        match thing {
+            Thing::Gold(amount) => game.hero.gold += amount,
+            Thing::Potion => game.hero.potions += 1,
+            Thing::Key => game.hero.keys += 1,
+            Thing::Crown => game.hero.crown = true,
+        }
+        game.say(format!("You find {}.", thing.name()));
+    }
@@
 pub fn drink(game: &mut Game) -> bool {
-    todo!()
+    let Some(potions) = game.hero.potions.checked_sub(1) else {
+        game.say("You have no potion.");
+        return false;
+    };
+    game.hero.potions = potions;
+    game.hero.hp = (game.hero.hp + SIP).min(FULL_HP);
+    true
@@
 pub fn open_door(game: &mut Game, door: Place) -> bool {
-    todo!()
+    let Some(keys) = game.hero.keys.checked_sub(1) else {
+        game.say("The door is locked.");
+        return false;
+    };
+    game.hero.keys = keys;
+    game.map.set(door, Tile::Floor);
+    true
```

```diff src/game.rs
 use crate::monsters::{Monster, fight};
-use crate::things::Thing;
+use crate::things::{Thing, open_door, pick_up};
@@ fn walk
                 self.hero.place = next;
+                pick_up(self);
@@ fn walk
             }
-            Tile::Door => {
-                self.say("The door is locked.");
-                false
-            }
+            Tile::Door => open_door(self, next),
```

## Quiz

`walk` returns `false` at a locked door, and `true` if a key opens it. Who needs this answer?

- [ ] nobody
- [x] the monsters, because they only get a turn when time passes
- [ ] the map
- [ ] the potion

If you open a door, all monsters that see you come one step closer. So think before you do it.
