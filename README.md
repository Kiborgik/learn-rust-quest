<div align="center">

# 🦀 Rust Quest

**A game for your terminal that teaches you Rust**

You start with one missing `!` and end with a dungeon game of your own.

[![CI](https://github.com/Kiborgik/learn-rust-quest/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Kiborgik/learn-rust-quest/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/Kiborgik/learn-rust-quest)](https://github.com/Kiborgik/learn-rust-quest/releases)
[![Rust 1.101+](https://img.shields.io/badge/rust-1.101%2B-orange.svg)](https://rustup.rs)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

[Your goal](#your-goal-the-last-dungeon) · [What you build](#what-you-build-on-the-way) · [What you learn](#what-you-learn) · [Start](#start)

![Two terminals. Left, the first quest: the compiler says that println needs an exclamation mark. Right, the last quest: a dungeon made of letters, with a hero, a dragon and a crown.](docs/screenshot.png)

</div>

You get small broken programs. You fix them in your own editor, and the game checks
every save. The compiler is the first dragon.

**267 quests, 35 regions, 35 bosses.** Made for people who already know another
language, like C#, Java, JavaScript, Python, Go or C++.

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
3. If it isn't right yet, you see the compiler error, the wrong line, or the
   test that fails.
4. If it is right, you get XP, a quiz question and the next quest.

Type `h` for a hint, `m` for the map and `?` for all commands.

<details>
<summary>All commands</summary>

| Type | To |
|---|---|
| `Enter` | check again |
| `h` | get a hint. It costs nothing |
| `s` | see our solution, after the last hint or after you win |
| `b` | read the lesson and the task again |
| `e` | read more about the last compiler error |
| `m` | see the map, your trophies and your streak |
| `go 9` | go to region 9. `go 3-2` and `go traits` work, too |
| `skip` | leave a quest for now |
| `echo` | answer old quiz questions |
| `beasts` | see the compiler errors that you have met |
| `restore` | start this quest again. Your own file is saved first |
| `reset` | start the whole game again |
| `q` | save and quit |

</details>

## Why it's fun

- Every boss is a different fight. The Hydra has one head for every compiler error,
  the Archmage fights a duel with your bot, and the Allocation Ogre eats every
  `clone()`.
- Compiler errors are monsters. The common ones have a card. It says what the error
  means and what you can do.
- You lose nothing. Hints are free, and a wrong answer costs nothing. Every quest has a
  solution. If you used a hint, you can win the quest again without one.
- Old questions come back after 1, 3, 7, 14 days and so on. So you don't forget the
  answers.
- There are 26 ranks, 120 trophies, combos and streaks. If you miss a day, a torch from
  your last boss can save your streak.
- Your work is safe. Updates only touch files that you haven't changed.

<p align="center">
  <img src="docs/boss.png" width="560" alt="A boss fight. Your bot found the way out of four mazes, but in the fifth one the Minotaur got it. The boss has 20 of 100 HP left.">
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

<details>
<summary>The pictures of this page as text</summary>

The first quest and the last quest:

```text
  🦀 RUST QUEST · Crab Hatchling · 0 XP · 0/267
  ░░░░░░░░░░░░░░░░░░░░ 200 XP to Tiny Crab
────────────────────────────────────────────────────────────────────────
  1 · The Village of Bindings  ◉○○○○○◇

  Quest 1-1  Wake up, Ferris  ⭐100 XP
  📜 exercises/lesson01/01_hello.rs
  📖 exercises/lesson01/01_hello.md
────────────────────────────────────────────────────────────────────────
  ⚙ Checking, try 1...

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

  🐾 The Wrong Costume (E0423, new in your bestiary). You use a name as
    something it is not. A macro needs a !, a struct needs { }.
────────────────────────────────────────────────────────────────────────
  Enter check · h hint (3) · b brief · e why · m map · ? more · q quit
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
  🦀 RUST QUEST · Bug Hunter · 16925 XP · 85/267 · 🔥5 · 🔦1
  ███████████████████░ 75 XP to Maze Runner
────────────────────────────────────────────────────────────────────────
  33 · The Labyrinth  ●●●●●●●◆

  👹 BOSS  The Minotaur  ⭐350 XP
  📜 exercises/lesson33/08_boss.rs
  📖 exercises/lesson33/08_boss.md
────────────────────────────────────────────────────────────────────────
  ⚙ Checking, try 1...

  ✘ It builds! But a test fails.

  ✘ the_fight  exercises/lesson33/08_boss.rs:45:9
      Maze 1: out after 18 turns.
      Maze 2: out after 50 turns.
      Maze 3: out after 30 turns.
      Maze 4: out after 36 turns.
      Maze 5: the Minotaur got you in turn 23.
      #####################
      #      E#       #   #
      # ##### # ### # ### #
      #   #   #   # #     #
      ### # ### ###.##### #
      # #   #     .M#     #
      # ### # ### #.# #####
      #       #.....#     #
      #####################

      The boss still stands.

  👹 Boss HP ████░░░░░░░░░░░░░░░░ 20/100 rage left
────────────────────────────────────────────────────────────────────────
  Enter check · h hint (4) · b brief · m map · ? more · q quit
```

</details>

**Just one check.** `cargo run -- check 3-2` checks one quest and stops.
`cargo run -- help` lists the rest.

**Your editor.** Zed, VS Code and Helix show the errors in `exercises/` without any
settings.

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

**Folders.** `exercises/` holds your files and `.quest/` your progress and
backups. Both stay on your PC, git ignores them. `starters/` is the original of
every quest, and `src/` is the game. It has no dependencies.

**Rustlings?** [Rustlings](https://github.com/rust-lang/rustlings) is great, and
official. Rust Quest has more topics and is more of a game. You can do both.

## Help

If a quest is broken, unclear or boring, please [open an issue](../../issues). If you
want to write a quest, you only need Markdown and a bit of Rust. See
[CONTRIBUTING.md](CONTRIBUTING.md).

## License

[MIT](LICENSE)
