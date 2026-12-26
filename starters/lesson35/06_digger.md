---
skill: Seeds | The same seed gives the same level again.
package: dungeon
stage: 6
open: src/dig.rs
---
# A New Level Every Time

> You could draw a hundred levels by hand. Or you write **one** function that makes a new level for every number.

Games with random dungeons are called **roguelikes**. Many of them make their levels in this way:

1. Start with a map that is only rock.
2. Make a random room. If it is too close to another room, don't use it. Try this 30 times.
3. Dig a tunnel from each room to the next one: first to the side, then up or down. So you can reach every room.
4. Put the hero into the first room, and the stairs into the last room.
5. Put monsters and things into the rooms.

The random numbers start with a **seed**. The same seed always gives the same numbers:

```rust
let mut state: u64 = 42;
let mut roll = || {
    state ^= state << 13;
    state ^= state >> 7;
    state ^= state << 17;
    state % 6 + 1
};
println!("{} {} {}", roll(), roll(), roll());
```

This is very useful. If somebody writes "seed 42 has a broken level", you can look at the same level.

`Dice` and `Room` are ready for you.

## Task

Write `dig(seed, depth)` in `src/dig.rs`. The map has the size `SIZE`.

- The hero can reach every place that isn't a wall.
- Every level has one staircase. Only the `LAST` level has none. It has the crown and exactly one dragon.
- There are more monsters than the number of the level. Each of them has its own place, and none is on the place of the hero.
- There is at least one potion. You decide about gold, keys and doors.
- The same `seed` and `depth` always give the same level.

## Checks

```checks
use dig::{LAST, SIZE, dig};
use game::Game;
use map::{Place, Tile, WAYS, step};
use monsters::Kind;
use std::collections::BTreeSet;
use things::Thing;

fn levels() -> impl Iterator<Item = (Game, String)> {
    let numbers = (1..=30).flat_map(|seed| (1..=LAST).map(move |depth| (seed, depth)));
    numbers.map(|(seed, depth)| {
        let game = dig(seed, depth);
        let picture = game.map.draw(|_| None);
        (game, format!("seed {seed}, level {depth}\n{picture}"))
    })
}

fn open_places(game: &Game) -> BTreeSet<Place> {
    let (width, height) = game.map.size();
    let all = (0..height).flat_map(|y| (0..width).map(move |x| (x, y)));
    all.filter(|place| game.map.tile(*place) != Tile::Wall).collect()
}

every_place_can_be_reached
    for (game, name) in levels() {
        let mut seen = BTreeSet::from([game.hero.place]);
        let mut open = vec![game.hero.place];
        while let Some(place) = open.pop() {
            let around = WAYS.map(|way| step(place, way)).into_iter().filter(|next| game.map.tile(*next) != Tile::Wall);
            open.extend(around.filter(|next| seen.insert(*next)));
        }
        assert_eq!(seen, open_places(&game), "not everything can be reached: {name}");
    }

rock_all_around
    for (game, name) in levels() {
        assert_eq!(game.map.size(), SIZE, "the map has the wrong size: {name}");
        let is_inside = |(x, y): Place| (1..SIZE.0 - 1).contains(&x) && (1..SIZE.1 - 1).contains(&y);
        assert!(open_places(&game).into_iter().all(is_inside), "a hole in the outer wall: {name}");
        assert!(open_places(&game).len() > 60, "too little floor: {name}");
    }

one_way_down
    for (game, name) in levels() {
        let stairs = open_places(&game).into_iter().filter(|place| game.map.tile(*place) == Tile::Stairs).count();
        let crowns = game.things.iter().filter(|(_, thing)| *thing == Thing::Crown).count();
        let wanted = if game.depth == LAST { (0, 1) } else { (1, 0) };
        assert_eq!((stairs, crowns), wanted, "the number of stairs and crowns is wrong: {name}");
        assert_ne!(game.map.tile(game.hero.place), Tile::Stairs, "you start on the stairs: {name}");
    }

monsters_and_things
    for (game, name) in levels() {
        let open = open_places(&game);
        let places: Vec<Place> = game.monsters.iter().map(|monster| monster.place).collect();
        assert!(places.len() > game.depth as usize, "too few monsters: {name}");
        let is_fine = |place: &Place| open.contains(place) && *place != game.hero.place;
        assert!(places.iter().all(is_fine), "a bad place for a monster: {name}");
        assert_eq!(places.iter().collect::<BTreeSet<_>>().len(), places.len(), "two monsters in one place: {name}");
        assert!(game.things.iter().all(|(place, _)| open.contains(place)), "a thing is in a wall: {name}");
        assert!(game.things.iter().any(|(_, thing)| *thing == Thing::Potion), "no potion: {name}");
        let dragons = game.monsters.iter().filter(|monster| monster.kind == Kind::Dragon).count();
        assert_eq!(dragons, usize::from(game.depth == LAST), "the number of dragons is wrong: {name}");
    }

the_same_number_the_same_level
    dig(7, 2) == dig(7, 2)
    dig(7, 2) != dig(8, 2)
    dig(7, 2) != dig(7, 3)
```

## Hints

- `let mut dice = Dice::new(seed * 100 + u64::from(depth));`
- `let mut rooms: Vec<Room> = Vec::new(); for _ in 0..30 { let room = Room::random(&mut dice); if rooms.iter().all(|other| !room.is_too_close(*other)) { rooms.push(room); } }`
- For a tunnel from `a` to `b`, first dig all `x` between them, in the row of `a`: `for x in a.0.min(b.0)..=a.0.max(b.0)`. Then dig all `y` between them, in the column of `b`.
- For a monster, take a random room from `rooms[1..]` and a random place in it. If another monster is there, try again.

## Solution

```diff src/dig.rs
 use crate::game::Game;
-use crate::map::Place;
+use crate::map::{Map, Place, Tile};
+use crate::monsters::{Kind, Monster};
+use crate::things::Thing;
@@
     pub fn is_too_close(self, other: Room) -> bool {
         let apart = |a: i32, a_size: i32, b: i32, b_size: i32| a > b + b_size || b > a + a_size;
         !apart(self.x, self.width, other.x, other.width) && !apart(self.y, self.height, other.y, other.height)
     }
 }

+fn random_place(rooms: &[Room], dice: &mut Dice) -> Place {
+    let room = rooms[dice.roll(0, rooms.len() as i32 - 1) as usize];
+    (dice.roll(room.x, room.x + room.width - 1), dice.roll(room.y, room.y + room.height - 1))
+}
+
+fn dig_rooms(rooms: &[Room]) -> Map {
+    let mut map = Map::solid(SIZE.0 as usize, SIZE.1 as usize);
+    for room in rooms {
+        for y in room.y..room.y + room.height {
+            for x in room.x..room.x + room.width {
+                map.set((x, y), Tile::Floor);
+            }
+        }
+    }
+    for [a, b] in rooms.array_windows() {
+        let (a, b) = (a.center(), b.center());
+        for x in a.0.min(b.0)..=a.0.max(b.0) {
+            map.set((x, a.1), Tile::Floor);
+        }
+        for y in a.1.min(b.1)..=a.1.max(b.1) {
+            map.set((b.0, y), Tile::Floor);
+        }
+    }
+    map
+}
+
 pub fn dig(seed: u64, depth: u32) -> Game {
-    todo!()
+    let mut dice = Dice::new(seed * 100 + u64::from(depth));
+    let mut rooms: Vec<Room> = Vec::new();
+    for _ in 0..30 {
+        let room = Room::random(&mut dice);
+        if rooms.iter().all(|other| !room.is_too_close(*other)) {
+            rooms.push(room);
+        }
+    }
+
+    let mut game = Game::new(dig_rooms(&rooms), rooms[0].center());
+    game.depth = depth;
+    let goal = rooms[rooms.len() - 1].center();
+    if depth == LAST {
+        game.things.push((goal, Thing::Crown));
+        game.monsters.push(Monster::new(Kind::Dragon, goal));
+    } else {
+        game.map.set(goal, Tile::Stairs);
+    }
+
+    for number in 0..=depth {
+        let kind = if number % 3 == 2 { Kind::Orc } else { Kind::Rat };
+        let mut place = random_place(&rooms[1..], &mut dice);
+        while game.monsters.iter().any(|monster| monster.place == place) {
+            place = random_place(&rooms[1..], &mut dice);
+        }
+        game.monsters.push(Monster::new(kind, place));
+    }
+    for thing in [Thing::Potion, Thing::Potion, Thing::Gold(10), Thing::Gold(25)] {
+        game.things.push((random_place(&rooms, &mut dice), thing));
+    }
+    game
```

## Quiz

A player writes: "I'm stuck behind a wall on level 3!" What do you ask for?

- [ ] a photo of the screen
- [x] the seed
- [ ] the name of the hero
- [ ] nothing, that can't happen

With the seed you get **the same** level on your PC. Then you can find the bug and write a test for it.
