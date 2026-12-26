---
skill: Lines on a grid | Go in equal parts along the longer side and round.
package: dungeon
stage: 3
open: src/light.rs
uses: levels.rs
---
# What the Hero Sees

> Now you see the whole map at once. This isn't exciting. In a real dungeon it is dark, and you only have a small torch.

The hero sees a place if there is no wall on the line between them. And the place must not be too far away for the torch.

How do you find the places on a line? Take the longer side as the number of steps. Then go in equal parts, and round the numbers:

```rust
let (from, to) = ((0_i32, 0_i32), (4, 2));
let steps = (to.0 - from.0).abs().max((to.1 - from.1).abs());
for i in 1..=steps {
    let part = f64::from(i) / f64::from(steps);
    let x = f64::from(from.0) + f64::from(to.0 - from.0) * part;
    let y = f64::from(from.1) + f64::from(to.1 - from.1) * part;
    print!("{:?} ", (x.round() as i32, y.round() as i32));
}
println!();
```

```output
(1, 1) (2, 1) (3, 2) (4, 2) 
```

For walls there is a better rule: you see a wall if you see the **floor next to it**. If you use lines for the walls, too, some of them are missing in the picture.

## Task

Write four functions in `src/light.rs`:

- `line` returns all places on the way from `from` to `to`. The first place isn't in the list, but the last one is.
- `sees` returns `true` if `to` is near enough and the way is open. Near enough means: `dx * dx + dy * dy` is not bigger than `TORCH * TORCH`. The way is open if all places **between** the two are floor or stairs.
- `is_lit` returns `true` for an open place if you see it or stand on it. For a wall or a door, it returns `true` if one of the eight places around it is open and lit.
- `picture` draws the game. The hero is `@`, and a place without light is a space. On a place with light, show the monster if there is one, or else the thing.

## Checks

```checks
mod levels;

use levels::level;
use light::{TORCH, is_lit, line, picture, sees};

straight_lines
    line((0, 0), (3, 0)) == [(1, 0), (2, 0), (3, 0)]
    line((2, 2), (0, 0)) == [(1, 1), (0, 0)]
    line((5, 5), (5, 5)).is_empty()

slanted_lines
    let slanted = line((0, 0), (6, 3));
    (slanted.len(), slanted.last()) == (6, Some(&(6, 3)))
    slanted.array_windows().all(|[a, b]| b.0 - a.0 == 1 && (0..=1).contains(&(b.1 - a.1)))

walls_block_the_view
    let game = level("#######\n#@.#..#\n#######");
    sees(&game.map, (1, 1), (2, 1))
    !sees(&game.map, (1, 1), (4, 1))
    is_lit(&game.map, (1, 1), (3, 1))
    !is_lit(&game.map, (1, 1), (4, 1))
    !is_lit(&game.map, (1, 1), (6, 1))

the_torch_has_a_limit
    let game = level(&format!("@{}", ".".repeat(20)));
    sees(&game.map, (0, 0), (TORCH, 0))
    !sees(&game.map, (0, 0), (TORCH + 1, 0))

what_you_see
    let game = level("#########\n#@.r.#.$#\n#.$..#.o#\n#########");
    picture(&game) == "######   \n#@.r.#   \n#.$..#   \n######   \n"

around_the_corner
    let game = level("#######\n#@....#\n#.###.#\n#.#o..#\n#######");
    let seen = picture(&game);
    !seen.contains('o')
    seen.lines().next() == Some("#######")
```

## Hints

- For the line, use the example and collect the places: `(1..=steps).map(|i| ...).collect()`
- `line(from, to).iter().rev().skip(1).all(|place| is_open(map, *place))`. This skips the last place, because it is the target.
- Write a small helper `fn is_open(map: &Map, place: Place) -> bool` for floor and stairs. You need it three times.
- In `picture`: `game.map.draw(|place| if place == game.hero.place { Some('@') } else if !is_lit(...) { Some(' ') } else { monster_sign(place).or(thing_sign(place)) })`

## Solution

```diff src/light.rs
 use crate::game::Game;
-use crate::map::{Map, Place};
+use crate::map::{Map, Place, Tile};
@@
+fn is_open(map: &Map, place: Place) -> bool {
+    matches!(map.tile(place), Tile::Floor | Tile::Stairs)
+}
+
 pub fn line(from: Place, to: Place) -> Vec<Place> {
-    todo!()
+    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
+    let steps = dx.abs().max(dy.abs());
+    let part = |way: i32, i: i32| (f64::from(way * i) / f64::from(steps)).round() as i32;
+    (1..=steps).map(|i| (from.0 + part(dx, i), from.1 + part(dy, i))).collect()
@@
 pub fn sees(map: &Map, from: Place, to: Place) -> bool {
-    todo!()
+    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
+    let is_near = dx * dx + dy * dy <= TORCH * TORCH;
+    is_near && line(from, to).iter().rev().skip(1).all(|place| is_open(map, *place))
@@
 pub fn is_lit(map: &Map, from: Place, place: Place) -> bool {
-    todo!()
+    let is_lit_floor = |place: Place| is_open(map, place) && sees(map, from, place);
+    let mut around = (-1..=1).flat_map(|dx| (-1..=1).map(move |dy| (place.0 + dx, place.1 + dy)));
+    if is_open(map, place) { is_lit_floor(place) } else { around.any(is_lit_floor) }
@@
 pub fn picture(game: &Game) -> String {
-    todo!()
+    game.map.draw(|place| {
+        if place == game.hero.place {
+            return Some('@');
+        }
+        if !is_lit(&game.map, game.hero.place, place) {
+            return Some(' ');
+        }
+        let monster = game.monsters.iter().find(|monster| monster.place == place);
+        let thing = game.things.iter().find(|(there, _)| *there == place);
+        monster.map(|monster| monster.kind.stats().sign).or(thing.map(|(_, thing)| thing.sign()))
+    })
```

## Quiz

The function `sees` tells you if the hero sees a place. Who else can use it?

- [ ] nobody, it's only for drawing
- [x] the monsters: if they see you, they come
- [ ] the map, to load faster
- [ ] the compiler

If a function answers one clear question, you can use it in many places. You need `sees` again in the next quest.
