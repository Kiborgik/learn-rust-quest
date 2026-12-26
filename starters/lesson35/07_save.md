---
skill: Round trips | `load(save(x))` has to give `x` again.
package: dungeon
stage: 7
open: src/save.rs
uses: levels.rs
---
# Save and Load

> You are on level 4, and the orc has only one hit point left. "Dinner is ready!" somebody calls. Now you need a save.

Your save is a text that people can read:

```text
depth 1
place 1 0
hp 20
gold 30
potions 0
keys 0
monster r 2 0 3
thing $ 3 0 10
map
#...>#
```

Each line has a word and some values. To read it, split the line into words and use a **slice pattern**:

```rust
for line in ["hp 20", "monster r 2 0 3", "hello"] {
    let words: Vec<&str> = line.split(' ').collect();
    match words[..] {
        ["hp", hp] => println!("{hp} points"),
        ["monster", sign, x, y, _] => println!("{sign} at {x}/{y}"),
        _ => println!("what is {line:?}?"),
    }
}
```

## Task

Write `save` and `load` in `src/save.rs`.

- A `monster` line has the sign, x, y and the hit points. A `thing` line has the sign, x, y and the amount of gold. If it isn't gold, the amount is 0.
- The log and the field `crown` of the hero are not in the save. If the hero has the crown, the game is over.
- `load` returns exactly the game that you saved.
- If `load` can't read a line, the error shows its number and its text: `line 3: I don't understand "hp many"`

## Checks

```checks
mod levels;

use dig::{LAST, dig};
use levels::level;
use save::{load, save};

the_format
    let mut game = level("#@r$>#");
    game.hero.gold = 30;
    save(&game) == "depth 1\nplace 1 0\nhp 20\ngold 30\npotions 0\nkeys 0\nmonster r 2 0 3\nthing $ 3 0 10\nmap\n#...>#\n"

save_then_load
    for seed in 1..=20 {
        let mut game = dig(seed, 1 + seed as u32 % LAST);
        (game.hero.hp, game.hero.gold, game.hero.potions, game.hero.keys) = (7, 120, 3, 1);
        game.log.clear();
        assert_eq!(load(&save(&game)), Ok(game), "seed {seed}");
    }

wounded_monsters
    let mut game = level("#@.oD!k#");
    game.monsters[0].hp = 1;
    game.hero.place = (2, 0);
    load(&save(&game)) == Ok(game)

broken_saves
    let good = save(&level("#@r#"));
    load(&good.replace("hp 20", "hp many")).unwrap_err().contains("line 3")
    load(&good.replace("monster r", "monster w")).unwrap_err().contains("line 7")
    load(&good.replace("gold 0", "silver 0")).unwrap_err().contains("line 4")
    load(&good.replace("#..#", "#..?")).is_err()
    load("").is_err()
    load("depth 1\nplace 1 0\n").is_err()
```

## Hints

- `writeln!(text, "monster {} {} {} {}", ...)` with `use std::fmt::Write;`, and at the end `text += &game.map.draw(|_| None);`
- First split the text at the map: `let (facts, map) = text.split_once("map\n").ok_or("there is no map")?;`
- Start with `let mut game = Game::new(map, (0, 0));` and then read line by line.
- Write a function for one line: `fn read(game: &mut Game, line: &str) -> Option<()>`. Then you can use `?`: `["hp", hp] => game.hero.hp = hp.parse().ok()?`. If it returns `None`, `load` makes the error with the number of the line.
- To find the kind for a sign: `Kind::ALL.into_iter().find(|kind| kind.stats().sign.to_string() == sign)?`

## Solution

```diff src/save.rs
 use crate::game::Game;
+use crate::map::Map;
+use crate::monsters::{Kind, Monster};
+use crate::things::Thing;
+use std::fmt::Write;

 pub fn save(game: &Game) -> String {
-    todo!()
+    let hero = &game.hero;
+    let mut text = format!("depth {}\nplace {} {}\n", game.depth, hero.place.0, hero.place.1);
+    text += &format!("hp {}\ngold {}\npotions {}\nkeys {}\n", hero.hp, hero.gold, hero.potions, hero.keys);
+    for Monster { kind, place: (x, y), hp } in &game.monsters {
+        writeln!(text, "monster {} {x} {y} {hp}", kind.stats().sign).unwrap();
+    }
+    for ((x, y), thing) in &game.things {
+        let amount = if let Thing::Gold(amount) = thing { *amount } else { 0 };
+        writeln!(text, "thing {} {x} {y} {amount}", thing.sign()).unwrap();
+    }
+    text + "map\n" + &game.map.draw(|_| None)
 }

+fn read(game: &mut Game, line: &str) -> Option<()> {
+    let words: Vec<&str> = line.split(' ').collect();
+    match words[..] {
+        ["depth", depth] => game.depth = depth.parse().ok()?,
+        ["place", x, y] => game.hero.place = (x.parse().ok()?, y.parse().ok()?),
+        ["hp", hp] => game.hero.hp = hp.parse().ok()?,
+        ["gold", gold] => game.hero.gold = gold.parse().ok()?,
+        ["potions", potions] => game.hero.potions = potions.parse().ok()?,
+        ["keys", keys] => game.hero.keys = keys.parse().ok()?,
+        ["monster", sign, x, y, hp] => {
+            let kind = Kind::ALL.into_iter().find(|kind| kind.stats().sign.to_string() == sign)?;
+            let place = (x.parse().ok()?, y.parse().ok()?);
+            game.monsters.push(Monster { kind, place, hp: hp.parse().ok()? });
+        }
+        ["thing", sign, x, y, amount] => {
+            let all = [Thing::Gold(amount.parse().ok()?), Thing::Potion, Thing::Key, Thing::Crown];
+            let thing = all.into_iter().find(|thing| thing.sign().to_string() == sign)?;
+            game.things.push(((x.parse().ok()?, y.parse().ok()?), thing));
+        }
+        _ => return None,
+    }
+    Some(())
+}
+
 pub fn load(text: &str) -> Result<Game, String> {
-    todo!()
+    let (facts, map) = text.split_once("map\n").ok_or("there is no map")?;
+    let map = Map::parse(map).map_err(|error| format!("the map is broken: {error:?}"))?;
+    let mut game = Game::new(map, (0, 0));
+    for (number, line) in (1..).zip(facts.lines()) {
+        read(&mut game, line).ok_or_else(|| format!("line {number}: I don't understand {line:?}"))?;
+    }
+    Ok(game)
```

## Quiz

Which test gives you the most trust in `save` and `load`?

- [ ] that `save` returns some text
- [ ] that `load` doesn't panic
- [x] that `load(&save(&game))` gives back exactly the same game, for many games
- [ ] that the file is small

If you forget to save a field, this test finds it.
