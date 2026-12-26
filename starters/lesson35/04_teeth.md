---
skill: Data instead of code | A new monster is one more line in a table.
package: dungeon
stage: 4
open: src/monsters.rs
uses: levels.rs
golden: with matches!
---
# Monsters

> The dungeon is quiet. **Too** quiet. Today the monsters move in, and they are hungry.

Every kind of monster is one line of data in `Kind::stats`: its sign, its name, its hit points, and how hard it bites.

In its turn, every monster follows these rules:

1. If it is next to the hero, it bites.
2. If it sees the hero, it goes one step closer.
3. If not, it waits.

If the hero walks into a monster, this is an **attack**. So the player needs no extra key for it.

Here you may get an error from the borrow checker: you can't change the game while you have a reference to a monster in it. So don't keep a reference. Use an index, and copy the values that you need:

```rust
struct Pack {
    wolves: Vec<i32>,
    meat: i32,
}

let mut pack = Pack { wolves: vec![2, 3], meat: 10 };
for i in 0..pack.wolves.len() {
    let hunger = pack.wolves[i];
    pack.meat -= hunger;
    pack.wolves[i] = 0;
}
println!("{} {:?}", pack.meat, pack.wolves);
```

## Task

In `src/monsters.rs`:

- `fight(game, index)`: this monster loses `HIT` points. If it has 0 or less, remove it from the list.
- `monsters_turn(game)`: every monster does one thing, see above. "Next to" means one step north, east, south or west. A step is closer if `|dx| + |dy|` gets smaller. A monster only walks on floor and stairs, and never onto another monster.

In `src/game.rs`, change `walk`: if there is a monster on the next place, fight it. The hero doesn't move, but time passes.

Use `say` to tell the player what happens.

## Checks

```checks
mod levels;

use levels::level;
use map::EAST;
use monsters::monsters_turn;

a_step_into_a_monster_is_an_attack
    let mut game = level("#####\n#@r.#\n#####");
    game.walk(EAST)
    game.monsters.is_empty()
    game.hero.place == (1, 1)

an_orc_takes_more
    let mut game = level("#@o#");
    game.walk(EAST);
    game.monsters[0].hp == 4
    game.walk(EAST);
    game.monsters.is_empty()

they_bite
    let mut game = level("#ro@o#");
    game.hero.hp = 10;
    monsters_turn(&mut game);
    game.hero.hp == 6
    game.monsters[2].place == (4, 0)

they_come_for_you
    let mut game = level("#######\n#@...r#\n#######");
    let mut places = Vec::new();
    for _ in 0..4 {
        monsters_turn(&mut game);
        places.push(game.monsters[0].place.0);
    }
    places == [4, 3, 2, 2]
    game.hero.hp == 19

they_only_come_if_they_see_you
    let mut game = level("#######\n#@.#.o#\n#######");
    monsters_turn(&mut game);
    game.monsters[0].place == (5, 1)

never_two_on_one_place
    let mut game = level("########\n#@.rr.o#\n#..r..o#\n########");
    for _ in 0..8 {
        monsters_turn(&mut game);
        let mut places: Vec<_> = game.monsters.iter().map(|monster| monster.place).collect();
        places.push(game.hero.place);
        places.sort();
        places.dedup();
        assert_eq!(places.len(), 6, "two of them are on the same place");
    }
```

## Hints

- In `walk`, before the tiles: `if let Some(index) = self.monsters.iter().position(|monster| monster.place == next) { fight(self, index); return true; }`
- Copy `kind` and `place` of the monster into variables. Then you can change the game.
- How far is it? `(a.0 - b.0).abs() + (a.1 - b.1).abs()`. If that is 1, bite.
- `WAYS.into_iter().map(|way| step(place, way)).find(|next| ...)` with three conditions: the place is open, it is closer, and no monster is there.

## Solution

```diff src/monsters.rs
 use crate::game::Game;
-use crate::map::Place;
+use crate::light::sees;
+use crate::map::{Place, Tile, WAYS, step};
@@
 pub fn fight(game: &mut Game, index: usize) {
-    todo!()
+    let name = game.monsters[index].kind.stats().name;
+    game.monsters[index].hp -= HIT;
+    if game.monsters[index].hp > 0 {
+        game.say(format!("You hit the {name}."));
+    } else {
+        game.monsters.remove(index);
+        game.say(format!("The {name} is dead."));
+    }
 }

+fn distance(a: Place, b: Place) -> i32 {
+    (a.0 - b.0).abs() + (a.1 - b.1).abs()
+}
+
 pub fn monsters_turn(game: &mut Game) {
-    todo!()
+    let hero = game.hero.place;
+    for index in 0..game.monsters.len() {
+        let Monster { kind, place, .. } = game.monsters[index];
+        if distance(place, hero) == 1 {
+            let Stats { name, bite, .. } = kind.stats();
+            game.hero.hp -= bite;
+            game.say(format!("The {name} bites you."));
+        } else if sees(&game.map, place, hero) {
+            let is_good = |next: &Place| {
+                matches!(game.map.tile(*next), Tile::Floor | Tile::Stairs)
+                    && distance(*next, hero) < distance(place, hero)
+                    && game.monsters.iter().all(|monster| monster.place != *next)
+            };
+            if let Some(next) = WAYS.map(|way| step(place, way)).into_iter().find(is_good) {
+                game.monsters[index].place = next;
+            }
+        }
+    }
```

```diff src/game.rs
 use crate::map::{Map, Place, Tile, step};
-use crate::monsters::Monster;
+use crate::monsters::{Monster, fight};
@@
     pub fn walk(&mut self, way: Place) -> bool {
         let next = step(self.hero.place, way);
+        if let Some(index) = self.monsters.iter().position(|monster| monster.place == next) {
+            fight(self, index);
+            return true;
+        }
```

## Quiz

The hit points and bites are in `Kind::stats`, and not in the code of the fight. Why is this good?

- [ ] the game runs faster
- [x] a new monster is one more line, and the fight doesn't change at all
- [ ] monsters need less memory
- [ ] nobody can cheat

People who design games change such numbers all the time. If the numbers are in one place, nobody has to change the rules.
