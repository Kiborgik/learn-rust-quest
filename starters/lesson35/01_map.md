---
skill: Grids | One `Vec` holds a grid: the index is `y * width + x`.
package: dungeon
stage: 1
open: src/map.rs
---
# The Map

> You have won against many monsters. "Now build your own dungeon," says the old guild master. "This time, other heroes will be afraid of **your** dragon."

This region is **one** project: a real game for the terminal. It only uses the standard library. There are eight quests and eight files, and each quest uses the code from the quests before. At the end you can play the game and send it to your friends.

First you need a map. You can store a grid in **one** `Vec`, row after row:

```rust
let width = 4;
let tiles: Vec<char> = "#####.>#".chars().collect();
let (x, y) = (2, 1);
println!("{}", tiles[y * width + x]);
```

Two rules will help you later:

- Everything outside of the map is a wall. So you never have to check if a place exists.
- `draw` takes a closure. For every place, this closure can return another sign, for example the hero or a rat. So the map doesn't have to know about them.

A place is a pair `(x, y)` of `i32`. So one step to the left of 0 is -1, and not a panic.

## Task

Write the four functions in `src/map.rs`.

- `parse` makes a map from a text. The signs are in `SIGNS`. If a row has another length than the first row, return `Crooked`. The first row has the number 1. The other errors are `Empty` and `Unknown`.
- `tile` returns what is at a place. Outside of the map, this is a `Wall`.
- `set` changes a place. Outside of the map, it does nothing.
- `draw` returns the map as a text, with a line break after each row. If the closure returns a sign for a place, use this sign.

## Checks

```checks
use map::{Map, MapError, Tile};

reading
    let map = Map::parse("####\n#.>#\n#+##").unwrap();
    map.size() == (4, 3)
    [(1, 1), (2, 1), (1, 2), (0, 0)].map(|place| map.tile(place)) == [Tile::Floor, Tile::Stairs, Tile::Door, Tile::Wall]

outside_is_solid_rock
    let map = Map::parse("..\n..").unwrap();
    [(-1, 0), (0, -1), (2, 0), (0, 2), (99, 99)].iter().all(|place| map.tile(*place) == Tile::Wall)

bad_maps
    Map::parse("") == Err(MapError::Empty)
    Map::parse("###\n##") == Err(MapError::Crooked { row: 2 })
    Map::parse("#?#") == Err(MapError::Unknown { sign: '?' })
    Map::parse("##\né#") == Err(MapError::Unknown { sign: 'é' })

digging
    let mut map = Map::solid(3, 2);
    map.set((1, 1), Tile::Floor);
    map.set((9, 9), Tile::Floor);
    map.set((-1, 1), Tile::Floor);
    map.draw(|_| None) == "###\n#.#\n"

drawing_on_top
    let map = Map::parse("####\n#.>#\n####").unwrap();
    map.draw(|place| (place == (1, 1)).then_some('@')) == "####\n#@>#\n####\n"
```

## Hints

- Write a helper: `fn index(&self, (x, y): Place) -> Option<usize>`. It returns `None` outside of the map, and `Some((y * width + x) as usize)` inside.
- `self.index(place).map_or(Tile::Wall, |i| self.tiles[i])`
- `SIGNS.iter().find(|(known, _)| *known == sign)` finds the tile for a sign. To find the sign for a tile, compare the second value.
- In `draw`, use two loops over `self.size()`. The sign for a place is `over((x, y)).unwrap_or(...)`.

## Solution

```diff src/map.rs
     pub fn size(&self) -> (i32, i32) {
         (self.width as i32, (self.tiles.len() / self.width) as i32)
     }

+    fn index(&self, (x, y): Place) -> Option<usize> {
+        let (width, height) = self.size();
+        let is_inside = (0..width).contains(&x) && (0..height).contains(&y);
+        is_inside.then(|| (y * width + x) as usize)
+    }
+
     pub fn parse(text: &str) -> Result<Map, MapError> {
-        todo!()
+        let width = text.lines().next().ok_or(MapError::Empty)?.chars().count();
+        let mut tiles = Vec::new();
+        for (row, line) in (1..).zip(text.lines()) {
+            if line.chars().count() != width {
+                return Err(MapError::Crooked { row });
+            }
+            for sign in line.chars() {
+                let known = SIGNS.iter().find(|(known, _)| *known == sign);
+                let (_, tile) = known.ok_or(MapError::Unknown { sign })?;
+                tiles.push(*tile);
+            }
+        }
+        Ok(Map { width, tiles })
@@
     pub fn tile(&self, place: Place) -> Tile {
-        todo!()
+        self.index(place).map_or(Tile::Wall, |i| self.tiles[i])
@@
     pub fn set(&mut self, place: Place, tile: Tile) {
-        todo!()
+        if let Some(i) = self.index(place) {
+            self.tiles[i] = tile;
+        }
@@
     pub fn draw(&self, over: impl Fn(Place) -> Option<char>) -> String {
-        todo!()
+        let (width, height) = self.size();
+        let mut picture = String::new();
+        for y in 0..height {
+            for x in 0..width {
+                let tile = self.tile((x, y));
+                let sign = SIGNS.iter().find(|(_, known)| *known == tile).map_or('?', |(sign, _)| *sign);
+                picture.push(over((x, y)).unwrap_or(sign));
+            }
+            picture.push('\n');
+        }
+        picture
```

## Quiz

Why is a place a pair of `i32` and not of `usize`?

- [ ] `usize` is too small
- [x] one step to the left of 0 is -1, and with `usize` that would panic
- [ ] a `Vec` can only be indexed with `i32`
- [ ] it's faster

A step can go in every direction, so you need negative numbers, too. Only your helper `index` turns a place into a `usize`.
