<div align="center">

<h1><img src="docs/logo.svg" width="100%" alt="Rust Quest"></h1>

**A game for your terminal that teaches you Rust**

You start with one missing `!` and end with a dungeon game of your own.

[![CI](https://github.com/Kiborgik/learn-rust-quest/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Kiborgik/learn-rust-quest/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/Kiborgik/learn-rust-quest)](https://github.com/Kiborgik/learn-rust-quest/releases)
[![Rust 1.101+](https://img.shields.io/badge/rust-1.101%2B-orange.svg)](https://rustup.rs)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

[Play it here](#play-it-right-here) · [Your goal](#your-goal-the-last-dungeon) · [What you build](#what-you-build-on-the-way) · [What you learn](#what-you-learn) · [Start](#start)

![A film of the game. A crab runs through the code and stops at an error. The file is fixed, and the crab gets XP and a new rank. A dragon loses its scales and falls. A panic breaks the screen. Then come the map, the reef, other colors, and the dungeon game at the end.](docs/play.webp)

</div>

You get small broken programs. You fix them in your own editor, and with every save a
crab runs through your code. The compiler is the first dragon.

**267 quests, 35 regions, 35 bosses.** Made for people who already know another
language, like C#, Java, JavaScript, Python, Go or C++.

## Play it right here

Three rooms, nothing to install. Click on your answer.

**Room 1.** A small monster sits in line 2. What is missing there?

```rust
fn main() {
    println("Hello, Rustacean!");
}
```

<details>
<summary>a) a second <code>;</code></summary>

The crab pokes the `;`. Nothing happens. Try another answer.

</details>
<details>
<summary>b) <code>System.out.</code> in front</summary>

That is another dungeon. They have more coffee there.

</details>
<details>
<summary>c) a <code>!</code> after <code>println</code></summary>

**Hit! +100 XP.** `println!` is a macro, and a macro needs a `!`. A door opens.

**Room 2.** You give your sword to a friend. What does this print?

```rust
fn main() {
    let sword = String::from("Rusty Blade");
    let friend = sword;
    println!("{sword}");
}
```

<details>
<summary>a) <code>Rusty Blade</code></summary>

In many languages, yes. Here a ghost laughs: your friend has the sword now.

</details>
<details>
<summary>b) an empty line</summary>

Your hand is empty, that is right. But the program never gets that far.

</details>
<details>
<summary>c) nothing, it doesn't compile</summary>

**Hit! +100 XP.** Every value has one owner, and now it is `friend`. Rust tells you this
before the program runs. Behind the next door, something big is breathing.

**The boss room.** The dragon has 10 health points, and your hit is worth 12. What does
this print?

```rust
fn main() {
    let dragon: u8 = 10;
    let hit: u8 = 12;
    println!("{}", dragon - hit);
}
```

<details>
<summary>a) nothing, it doesn't compile</summary>

**The dragon has fallen! +250 XP.** A `u8` goes from 0 to 255. The compiler does the math
before you run the program, and it says no.

You are ready for the real game: [start here](#start).

</details>
<details>
<summary>b) <code>-2</code></summary>

A `u8` has no numbers below zero. The dragon yawns.

</details>
<details>
<summary>c) <code>254</code></summary>

Then the dragon would feel better than before. Rust doesn't let that happen by accident.

</details>

</details>

</details>

## Your goal: The Last Dungeon

The last region is one big project. You write a whole game for the terminal, file by
file, and you only need Rust itself for it:

- a map with walls, doors and stairs
- a torch, so you only see what is near
- rats, orcs and a dragon that follow you and bite
- gold, potions, keys and a crown
- a new dungeon for every number
- a save file

At the end, a bot walks through twenty of your dungeons and looks for mistakes. After
that, the game is yours. Play it, change it, and send it to your friends.

<p align="center">
  <img src="docs/dungeon.webp" width="640" alt="The finished game. A bot walks through five levels, fights rats, orcs and the dragon, and finds the crown.">
</p>
<p align="center"><i>The finished game. A bot plays dungeon 5.</i></p>

## What you build on the way

| You write | Region |
|---|---|
| a bot that fights a duel with the Archmage | [The Academy of Forms](starters/lesson08/README.md) |
| a bot that finds the way out of a maze, while the Minotaur follows it | [The Labyrinth](starters/lesson33/README.md) |
| a library that reads and rolls dice like `2d6+3` | [The Workshop](starters/lesson13/README.md) |
| a command line tool that keeps a list of your things | [The Town Square](starters/lesson17/README.md) |
| your own async runtime, like a very small `tokio` | [The Hourglass Desert](starters/lesson20/README.md) |
| a web server that you open in your browser | [The Harbor Gate](starters/lesson24/README.md) |
| a quest board: database, server, client and command line tool in one project | [The Guild Board](starters/lesson26/README.md) |
| a small language for magic spells, made with macros | [The Spellwright](starters/lesson27/README.md) |

## What you learn

<img src="docs/path.svg" width="100%" alt="The journey. A crab walks past 35 regions in five acts, from the first village to the crown.">

| Act | Topics |
|---|---|
| **I: First Steps** | variables, loops, ownership and borrowing, structs, enums, collections and text |
| **II: Real Rust** | errors, traits and generics, iterators, tests, algorithms, lifetimes, smart pointers, threads |
| **III: The Workshop** | modules and crates, files, JSON and TOML, text tools, command line apps, fast programs |
| **IV: The Connected World** | async, logging, web clients and servers, databases, one big project |
| **V: Master Crafts** | macros, testing tools, unsafe Rust and C, good APIs, and your own game |

You learn today's Rust: version 1.101, edition 2024 and the newest crates. Every region
has a cheat sheet that you can also use for your own projects.

## Start

You need [Rust 1.101 or newer](https://rustup.rs). If you have Rust already, run
`rustup update`.

```sh
git clone https://github.com/Kiborgik/learn-rust-quest
cd learn-rust-quest
cargo run
```

The game makes a folder `exercises/`. Open it in your editor, next to the terminal.

## How a quest works

1. Read the page in the terminal: a short lesson, an example and your task.
2. Fix the file and save it. The game checks it at once.
3. If it isn't right yet, the crab stops at the line. You see the compiler error, the
   wrong output or the test that fails, and what you can do about it.
4. If it is right, you get XP, a new skill, a quiz question and the next quest.

Type `h` for a hint, `m` for the map and `?` for all commands.

<details>
<summary>All commands</summary>

| This quest | |
|---|---|
| `Enter` | check again |
| `h` | get a hint. It costs nothing |
| `b` | read the lesson and the task again |
| `e` | read more about the last compiler error |
| `s` | see our solution next to yours, after the last hint or after you win |
| `o` | open your file in your editor, at the line of the error |
| `tries` | see your tries as a film. `back 2` gets the files of try 2 again |
| `again 1-3` | play an old quest again, in a race with your first tries |
| `plus` | play a cleared region again, but start with empty files |
| `challenge` | get a code for a friend, who can race against you with `go` |
| `restore` | start this quest again. Your own file is saved first |

| Where to go | |
|---|---|
| `m` | see the map. `m 9` shows region 9 |
| `go 9` | go to region 9. `go 3-2` and `go traits` work, too |
| `skip` | leave a quest for now |
| `five` | you only have five minutes: one question and one small quest |
| `dungeon` | five rooms with questions, three hearts, once a day |
| `echo` | answer old quiz questions |
| `book` | all skills that you have learned. `book vec` looks for a word |
| `beasts` | see the compiler errors that you have met |
| `code` | see a piece of this game that you can read now |
| `sky`, `reef`, `parade` | see what grew out of your wins |
| `trophies` | see what you have won, and what is still open |

| The game | |
|---|---|
| `me` | see your crab: its class, its flame, its hats and its story |
| `name Olaf`, `hat pirate` | give your crab a name and a hat |
| `card` | make a picture of your crab for your GitHub page |
| `make bakery` | write your own quest. `play bakery` plays it |
| `skin amber` | use other colors |
| `sound` | turn 8-bit sound on or off |
| `rest` | sit at the campfire for 3 minutes. The next win gives more XP |
| `reset` | start the whole game again |
| `q` | save and quit |

</details>

## Why it's fun

- Every boss is a different fight. The Hydra has one head for every compiler error,
  the Archmage fights a duel with your bot, and the Allocation Ogre eats every
  `clone()`. The picture of the boss is its health bar.
- Compiler errors are monsters. For the common ones, a short film shows what went wrong
  in memory. Beat one in three quests, and it becomes tame. When you meet it again, it
  shows you how you fixed it last time.
- If your program panics, the screen breaks. If it never ends, a snake grows around it.
- You lose nothing. Hints are free, and a wrong answer costs nothing. Every quest has a
  solution. If you used a hint, you can win the quest again without one.
- Old questions come back after 1, 3, 7, 14 days and so on. So you don't forget the
  answers. On the road, a gremlin changes one sign in your own old code, and you find it.
- After a win, `rustfmt` and `clippy` give you a seal or a tip, and every quest has a
  golden goal. So your code also gets better.
- After each region you see a piece of the real code of this game, and a small change
  that you can try.
- Your crab grows with you. There are 26 ranks, 140 trophies, hats, streaks and some
  secrets. If you miss a day, a torch can save your streak.
- Your work is safe. The game keeps your tries, and updates only touch files that you
  haven't changed.

<p align="center">
  <img src="docs/disasters.webp" width="750" alt="Four ways to break a program. A panic breaks the screen, a counter jumps from 255 to 0, a tower of function calls falls over, and a snake grows around an endless loop.">
</p>
<p align="center">
  <img src="docs/pages.webp" width="750" alt="Six pages of the game: the map, a night sky with a star for every skill, the daily dungeon, a reef with plants, fish and coins, a piece of the code of the game, and your crab with its class, flame and hats.">
</p>

## All regions

Play from top to bottom. The numbers are only names. Each region has a link to its
cheat sheet.

<details>
<summary>Show all 35 regions and their bosses</summary>

### Act I: First Steps

| # | Region | You learn | Boss |
|---|---|---|---|
| 1 | [The Village of Bindings](starters/lesson01/README.md) | variables, types and functions | The Compiler Dragon |
| 2 | [The Winding Caves](starters/lesson02/README.md) | control flow: if, loops, ranges, match | The Cave Troll |
| 3 | [The Bridge of Ownership](starters/lesson03/README.md) | ownership and borrowing | The Borrow Golem |
| 4 | [The Guild Hall](starters/lesson04/README.md) | structs and methods | The Guild Champion |
| 5 | [The Shapeshifter Swamp](starters/lesson05/README.md) | enums and patterns | The Hydra of Variants |
| 6 | [The Merchant's Bazaar](starters/lesson06/README.md) | collections and text | The Bazaar Baron |

### Act II: Real Rust

| # | Region | You learn | Boss |
|---|---|---|---|
| 7 | [The Fortress of Failure](starters/lesson07/README.md) | error handling | The Fortress Gatekeeper |
| 8 | [The Academy of Forms](starters/lesson08/README.md) | traits and generics | The Archmage |
| 9 | [The River of Iterators](starters/lesson09/README.md) | closures and iterators | The River Serpent |
| 32 | [The Mimic Vault](starters/lesson32/README.md) | writing tests and finding bugs | The Mimic King |
| 33 | [The Labyrinth](starters/lesson33/README.md) | algorithms and data structures | The Minotaur |
| 10 | [The Timeless Library](starters/lesson10/README.md) | lifetimes | The Librarian Lich |
| 11 | [The Clockwork Tower](starters/lesson11/README.md) | smart pointers | The Clockwork Titan |
| 12 | [The Hive of Threads](starters/lesson12/README.md) | fearless concurrency | The Hive Queen |

### Act III: The Workshop

| # | Region | You learn | Boss |
|---|---|---|---|
| 13 | [The Workshop](starters/lesson13/README.md) | Cargo, modules and crates | The Dice Tower |
| 31 | [The Flooded Cellars](starters/lesson31/README.md) | files, folders and streams | The Leviathan of Logs |
| 14 | [The Error Forge](starters/lesson14/README.md) | errors in practice: thiserror and anyhow | The Config Wraith |
| 15 | [The Archive](starters/lesson15/README.md) | data files: serde, JSON and TOML | The Archivist |
| 16 | [The Scriptorium](starters/lesson16/README.md) | text tools: itertools and regex | The Ink Kraken |
| 17 | [The Town Square](starters/lesson17/README.md) | command line apps with clap | The Tax Collector |
| 34 | [The Weigh House](starters/lesson34/README.md) | making programs fast and light | The Allocation Ogre |
| 18 | [The Observatory](starters/lesson18/README.md) | using all cores with rayon | The Swarm of Stars |

### Act IV: The Connected World

| # | Region | You learn | Boss |
|---|---|---|---|
| 19 | [The Mirror Palace](starters/lesson19/README.md) | advanced traits and types | The Sphinx |
| 20 | [The Hourglass Desert](starters/lesson20/README.md) | how async works inside | The Oracle of Later |
| 21 | [The Courier Guild](starters/lesson21/README.md) | async programs with tokio | The Tempest |
| 22 | [The Watchtower](starters/lesson22/README.md) | logging with tracing | The Silent Saboteur |
| 23 | [The Raven Post](starters/lesson23/README.md) | asking servers with reqwest | The Thousand-Eyed Raven |
| 24 | [The Harbor Gate](starters/lesson24/README.md) | web servers with axum | The Harbor Colossus |
| 25 | [The Deep Vault](starters/lesson25/README.md) | databases with sqlx | The Great Bookworm |
| 26 | [The Guild Board](starters/lesson26/README.md) | one big project: rules, database, server, client | Opening Night |

### Act V: Master Crafts

| # | Region | You learn | Boss |
|---|---|---|---|
| 27 | [The Spellwright](starters/lesson27/README.md) | writing macros with macro_rules! | The Grimoire |
| 28 | [The Tribunal](starters/lesson28/README.md) | testing tools: rstest, proptest, insta, mockall | The Iron Judge |
| 29 | [The Abyss](starters/lesson29/README.md) | unsafe Rust and talking to C | The Chained Demon |
| 30 | [The Architects' Court](starters/lesson30/README.md) | designing APIs that people like | The Grand Architect |
| 35 | [The Last Dungeon](starters/lesson35/README.md) | your own game, from the first wall to the last dragon | The Last Dungeon |

Up to the Hive of Threads you only need Rust itself. After that, some quests
use real crates. Cargo downloads them on the first build. The checks never use
the internet.

</details>

## Good to know

**Plain mode.** `cargo run -- --plain` or `NO_COLOR=1` turns off colors and
animation. It is made for screen readers and logs. It is always on if the output
isn't a terminal. Everything has a sign or a word, and never only a color.

**Colors.** `skin` shows nine looks, from a modern terminal to an old amber screen, an
arcade machine, a handheld with four shades and a sheet of paper. All of them are made for
reading.

<p align="center">
  <img src="docs/skins.webp" width="750" alt="The same fight in eight skins: rust, arcade, amber, green, handheld, paper, grey and clear.">
</p>

**Window.** With 100 columns or more, the lesson and your task stand side by side. A narrow
window shows one below the other.

<details>
<summary>The game as text</summary>

The first quest and the last quest:

```text
The Village of Bindings  Crab Hatchling · 0/267
◆ 1-1  Wake up, Ferris
  >-----B
  The Wrong Costume: 1 error

✘ The compiler blocks your path!

error[E0423]: cannot find function `println` in this scope
 --> exercises/lesson01/01_hello.rs:2:5
  |
2 |     println("Hello, Rustacean!");
  |     ^^^^^^^ not found in this scope
  |
  = note: a macro named `println` exists in another namespace
help: use `!` to invoke the macro
  |
2 |     println!("Hello, Rustacean!");
  |            +

The Wrong Costume hides in line 2. New in your book.
You use a name as something it is not.
Weakness: A macro needs a `!`, a struct needs `{ }`.

  Enter check · h hint (3) · b lesson · e why · o editor · m map
  ? more · q quit
```

```text
      #######
       .....
        ... #
        ...
         .
  #######.#######
   ......@......
  ###....D...####
    #........#
    #....*...##
     ..r......
    # .......##
     #########

  depth 5   hp 7   gold 105   potions 5   keys 0
    The rat is dead.
    You find a potion.
    The dragon bites you.
```

A boss fight:

```text
The Village of Bindings  Borrow Squire · 6/267
◆ BOSS  The Compiler Dragon                                        try 1
  ######>
  The Compiler Dragon: 8/22 scales
  "Go on, I am right behind you."

  ◈ Your oath: I will not use a hint.

◆ YOUR BAG
  ✦ Variables  1-2
    `let` makes a variable, and Rust finds its type.
  ✦ Number types  1-4
    Rust never mixes two number types. You convert with `as`.
  ✦ Functions  1-6
    The last line without a `;` is the result.

⬆ Better: 22 → 8 left.

✘ The compiler raises its shield.

error[E0425]: cannot find function `critical_hit` in this scope
  --> exercises/lesson01/07_boss.rs:57:20
   |
57 |         assert_eq!(critical_hit(50, 2), 100);
   |                    ^^^^^^^^^^^^ not found in this scope

✘ lines 58, 59: cannot find function `critical_hit` in this scope
✘ lines 64, 65, 66: cannot find function `average_damage` in this scope
✘ lines 71, 72: cannot find function `dodge` in this scope
Start with the first error. Then some of the others often go away.

The Nameless One hides in line 57.
Rust doesn't know this name.
Weakness: Check the spelling. Create it first, or import it.

  Enter check · h hint (4) · b lesson · e why · o editor · m map
  ? more · q quit
```

</details>

**Just one check.** `cargo run -- check 3-2` checks one quest and stops.
`cargo run -- help` lists the rest.

**Your editor.** Zed, VS Code and Helix show the errors in `exercises/` without any
settings. With `o` the game opens your file at the line of the error.

<details>
<summary>Settings for Neovim, Emacs and RustRover</summary>

Run `cargo run` once and add this to rust-analyzer:

```jsonc
"linkedProjects": ["Cargo.toml", "exercises/Cargo.toml"],
"files": { "exclude": ["starters"] }
```

- **Neovim**: in the `rust-analyzer` settings of lspconfig or rustaceanvim.
- **Emacs**: `lsp-rust-analyzer-linked-projects` in lsp-mode, or the same keys in eglot.
- **RustRover**: Cargo tool window, **+**, pick `exercises/Cargo.toml`.

</details>

**Folders.** `exercises/` holds your files, `.quest/` your progress, your tries and
backups, and `my-quests/` the quests that you write. They stay on your PC, git ignores
them. `starters/` is the original of every quest, and `src/` is the game. It has no
dependencies.

**Rustlings?** [Rustlings](https://github.com/rust-lang/rustlings) is great, and
official. Rust Quest has more topics and is more of a game. You can do both.

## Help

If a quest is broken, unclear or boring, please [open an issue](../../issues). If you
want to write a quest, you only need Markdown and a bit of Rust. Type `make` in the game
to start one, and see [CONTRIBUTING.md](CONTRIBUTING.md).

## License

[MIT](LICENSE)
