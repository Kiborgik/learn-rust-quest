---
skill: The game loop | Show the state, take a command, change the state, repeat.
package: dungeon
stage: 8
open: src/play.rs
uses: bot.rs
fight: score 20 dungeons
---
# The Last Dungeon

> The map, the monsters and the treasure are ready. Only one thing is missing: the loop that makes a game out of them.

```art
        #####################################################
        #...........#      #.......#         #..............#
        #...@.......########.......###########......o.......#
        #...........+..............+................o....>..#
        #...........########..r....#    #####......!........#
        #############      #.......#    #...#...............#
                           ####.####    #.k.#################
                              #.#########...#
               ##########     #.............#
               #........#######.#########...#     ______
               #...*....+.......#       #####    /      \
               #..DDDD..#########               | () ()  |
               #.DDDDDD.#                        \  ^   /
               ##########                         |||||
                                                  |||||
```

A game is a loop: show the state, ask for a command, change the state, and let the monsters move. This repeats until the game is over.

`play` gets a **closure** that looks at the game and returns the next command. In `main.rs`, this closure reads the keyboard. In the test, it is a **bot**. The bot walks through twenty of your dungeons. It picks up everything, it fights, and it finds mistakes from all eight quests.

Each broken dungeon is one HP.

## Task

In `src/play.rs`:

- `command` turns a key into a `Command`. With `w`, `a`, `s` and `d` you walk north, west, south and east. `q` is `Drink`, `e` is `Wait` and `x` is `Leave`. For everything else, return `None`.
- `play` starts with `dig(seed, 1)`. In each round it calls `next` and runs this command.
- If time passes, the monsters have their turn. Time also passes if you wait, but not if you walk into a wall.
- If the hero has no hit points left, return `Dead`. With the crown, return `Won`. After the command `Leave`, return `Left`.
- On the stairs, the next level begins. The hero keeps the hit points, the gold, the potions and the keys.

## Checks

```checks
mod bot;

use map::{EAST, NORTH, SOUTH, WEST};
use play::{Command, Ending, command, play};

the_fight
    HP: bot::broken_dungeons()

every_key_has_a_command
    let known = ["w", "a", "s", "d", "q", "e", "x"].map(command);
    let walks = [NORTH, WEST, SOUTH, EAST].map(|way| Some(Command::Walk(way)));
    known[..4] == walks
    known[4..] == [Some(Command::Drink), Some(Command::Wait), Some(Command::Leave)]
    (command("dance"), command("")) == (None, None)

leaving_ends_the_game
    play(1, |_| Command::Leave) == Ending::Left

walls_cost_no_time
    let mut turns = 0;
    let mut hp = Vec::new();
    play(3, |game| {
        turns += 1;
        hp.push(game.hero.hp);
        let blocked = |way: &(i32, i32)| game.map.tile(map::step(game.hero.place, *way)) == map::Tile::Wall;
        let wall = map::WAYS.into_iter().find(blocked);
        if turns > 200 { Command::Leave } else { wall.map_or(Command::Walk(WEST), Command::Walk) }
    });
    println!("{hp:?}");
    hp.last() == Some(&20)
```

## Hints

- `let mut game = dig(seed, 1); loop { let time_passes = match next(&game) { ... }; ... }`
- `Command::Walk(way) => game.walk(way), Command::Drink => drink(&mut game), Command::Wait => true, Command::Leave => return Ending::Left`
- The order is important: first check the crown, then the stairs. Then the monsters have their turn. At the end, check if the hero is still alive.
- For the next level: `let deeper = dig(seed, game.depth + 1); let hero = Hero { place: deeper.hero.place, ..game.hero }; game = Game { hero, ..deeper };`

## Solution

```diff src/play.rs
-use crate::game::Game;
-use crate::map::Place;
+use crate::dig::dig;
+use crate::game::{Game, Hero};
+use crate::map::{EAST, NORTH, Place, SOUTH, Tile, WEST};
+use crate::monsters::monsters_turn;
+use crate::things::drink;
@@
 pub fn command(word: &str) -> Option<Command> {
-    todo!()
+    match word {
+        "w" => Some(Command::Walk(NORTH)),
+        "a" => Some(Command::Walk(WEST)),
+        "s" => Some(Command::Walk(SOUTH)),
+        "d" => Some(Command::Walk(EAST)),
+        "q" => Some(Command::Drink),
+        "e" => Some(Command::Wait),
+        "x" => Some(Command::Leave),
+        _ => None,
+    }
@@
 pub fn play(seed: u64, mut next: impl FnMut(&Game) -> Command) -> Ending {
-    todo!()
+    let mut game = dig(seed, 1);
+    loop {
+        let time_passes = match next(&game) {
+            Command::Walk(way) => game.walk(way),
+            Command::Drink => drink(&mut game),
+            Command::Wait => true,
+            Command::Leave => return Ending::Left,
+        };
+        if game.hero.crown {
+            return Ending::Won { gold: game.hero.gold };
+        }
+        if game.map.tile(game.hero.place) == Tile::Stairs {
+            let deeper = dig(seed, game.depth + 1);
+            let hero = Hero { place: deeper.hero.place, ..game.hero };
+            game = Game { hero, ..deeper };
+            continue;
+        }
+        if time_passes {
+            monsters_turn(&mut game);
+        }
+        if game.hero.hp <= 0 {
+            return Ending::Dead { depth: game.depth };
+        }
+    }
```

## Quiz

`play` takes a closure for the commands. Why is this good?

- [ ] it's shorter
- [x] the same game works with a keyboard, a bot, a replay or a network, and `play` never changes
- [ ] closures are faster than `read_line`
- [ ] the compiler demands it

You saw this idea in many regions: take the keyboard, the clock or the server as an argument. Then your code is easy to test and easy to change.

## Victory

The bot has played all your dungeons. Now it's your turn. Go to the folder `exercises`:

```sh
cargo run -p dungeon
cargo run -p dungeon -- 42
```

This isn't an exercise anymore. It is **your** game. Give it a name and add a monster of your own. Then build it with `--release` and send the program to a friend.

In region 1, you wrote your first lines of Rust. Now you have written a whole game. Well done!
