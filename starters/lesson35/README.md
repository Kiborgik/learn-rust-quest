# 35 · The Last Dungeon

A complete game that you write yourself, without any crates. You find it in `exercises/lesson35/dungeon`.

| Quest | File | What it does |
|---|---|---|
| 35-1 | `map.rs` | walls, floors, doors and stairs |
| 35-2 | `game.rs` | the state of the game, and the first step |
| 35-3 | `light.rs` | what you can see with a torch |
| 35-4 | `monsters.rs` | monsters that see you, follow you and bite |
| 35-5 | `things.rs` | gold, potions, keys and doors |
| 35-6 | `dig.rs` | a new level for every number |
| 35-7 | `save.rs` | saves the game as a text, and loads it |
| Boss | `play.rs` | the loop that makes a game out of it |

```sh
cargo run -p dungeon          # in the folder exercises
cargo run -p dungeon -- 42    # another dungeon
```

| Sign | Is |
|---|---|
| `@` | you |
| `#` `.` `+` `>` | wall, floor, door, stairs down |
| `r` `o` `D` | rat, orc, dragon |
| `$` `!` `k` `*` | gold, potion, key, the crown |

## Why it's built like this

- The **rules** are functions on the **state**, the struct `Game`. They don't use the screen or the keyboard. So you can test everything.
- `play` gets its next command from a **closure**. The real game asks the keyboard, the test asks a bot.
- The random numbers start with a **seed**. The same number always gives the same dungeon, so you can repeat every bug.
- Signs, hit points and bites are **data**. A new monster is one line.

## Your turn

- a monster of your own, with a name and a sign
- a bow that hits everything in a line. You already have the function `line`
- magic scrolls, armor, traps
- remember what you have seen, and draw it darker
- other colors: change the table `COLORS` in `main.rs`. 31 is red, 32 is green, 33 is yellow
- a high score in a file, see region 31
