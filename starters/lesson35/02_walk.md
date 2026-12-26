---
skill: State and rules | Rules change the state and don't print anything.
package: dungeon
stage: 2
open: src/game.rs
uses: levels.rs
---
# The First Step

> The first room is ready, but nothing moves. Today your hero walks for the first time.

A game has a **state** and **rules**. The state is the struct `Game`: the map, the hero, the monsters, the things on the floor, and a log. This struct is ready.

The rules are functions that change the state. They don't print anything, and they don't read the keyboard. So a test can play your game, and later a bot, too.

The first rule is `walk`. It returns a `bool`: **did time pass?** If the hero walks into a wall, no time passes, and the monsters can't move. You will need this later.

```rust
let (position, wall) = (3, 4);
let next = position + 1;
let time_passes = next != wall;
println!("{time_passes}");
```

## Task

Write `walk` in `src/game.rs`. `way` is one of `NORTH`, `EAST`, `SOUTH` and `WEST`. `step` in `map.rs` returns the next place.

- If there is floor or a staircase, go there and return `true`.
- If there is a wall or a door, stay, `say` something and return `false`. You add the keys in a later quest.

## Checks

```checks
mod levels;

use levels::level;
use map::{EAST, NORTH, SOUTH, WEST};

walking
    let mut game = level("#####\n#@..#\n#...#\n#####");
    game.walk(EAST) && game.walk(EAST) && game.walk(SOUTH) && game.walk(WEST)
    game.hero.place == (2, 2)

walls_are_hard
    let mut game = level("###\n#@#\n###");
    [NORTH, EAST, SOUTH, WEST].into_iter().all(|way| !game.walk(way))
    game.hero.place == (1, 1)

the_edge_of_the_world
    let mut game = level("@.");
    !game.walk(NORTH) && !game.walk(WEST)
    game.walk(EAST) && !game.walk(EAST)
    game.hero.place == (1, 0)

a_wall_writes_to_the_log
    let mut game = level("#@.");
    game.walk(WEST);
    game.log.len() == 1

onto_the_stairs
    let mut game = level("@>");
    game.walk(EAST)
```

## Hints

- `let next = step(self.hero.place, way);`
- `match self.map.tile(next) { Tile::Floor | Tile::Stairs => { ... } Tile::Wall => { ... } Tile::Door => { ... } }`
- `self.say("There is a wall.");`

## Solution

```diff src/game.rs
-use crate::map::{Map, Place};
+use crate::map::{Map, Place, Tile, step};
@@
     pub fn walk(&mut self, way: Place) -> bool {
-        todo!()
+        let next = step(self.hero.place, way);
+        match self.map.tile(next) {
+            Tile::Floor | Tile::Stairs => {
+                self.hero.place = next;
+                true
+            }
+            Tile::Wall => {
+                self.say("There is a wall.");
+                false
+            }
+            Tile::Door => {
+                self.say("The door is locked.");
+                false
+            }
+        }
```

## Quiz

Why does `walk` change only the state, and print nothing?

- [ ] printing is slow
- [x] so that a test, a bot or another screen can use the same rules
- [ ] `println!` doesn't work in a library
- [ ] the log would get too long

You did the same with the guild board in region 26. The rules don't know anything about the screen.
