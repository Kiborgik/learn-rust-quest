# Changelog

## 1.0.7

Run `git pull` and `cargo run` to update. Your progress and your files stay.

### Improvements

- Some films were too fast to read. The error sign, the text of a crash and the films about
  errors stay longer now.
- In a fight with tests, you can see every hit.
- `tries` shows each try for longer.

### Bug Fixes

- On a busy PC, you could lose against the boss of region 20 even with a right solution. This
  boss counts turns now, not time.
- If you pressed Enter during a film, the game also started a new check or skipped a page.
- If you pressed Enter during a film, the last picture was one line too low.
- A new save didn't stop every film.
- It snowed in the films about errors.
- In the films about errors, a new value was gone for a moment.
- The overflow film didn't show the last number of the counter.

## 1.0.0

Run `git pull` and `cargo run` to update. Your progress and your files stay.

### New Features

Every save:

- A crab runs through your code and stops at the first error. The sky above it shows how
  many problems are left.
- A panic breaks the screen, an overflow rolls a counter over, a function that calls itself
  forever builds a tower, and a loop without an end wakes a snake.
- Compiler errors have a face now, and the common ones have a short film that shows what
  went wrong in memory. Beat an error in three quests, and it is tame.
- When you meet an error again, the game shows you how you fixed it last time.
- Three better saves in a row light the frame, and your next win gives double XP.
- `tries` plays your tries as a film, and `back 2` gets the files of try 2 again.
- `o` opens your file in your editor, at the line of the error.
- `sound` turns on 8-bit sound.

When you win:

- Every quest teaches a skill with a name. `book` shows all of them.
- `rustfmt` and `clippy` give your code a seal or a tip, and every quest has a golden goal.
- Sometimes you find a chest with a true story about Rust, and XP, a torch or a hat.
- After each region you see a piece of the real code of this game, with a small change to
  try. `code` shows it again.
- The picture of a boss is its health bar. Before the fight you pack three skills into a
  bag, and you can swear an oath for double XP. The error that you met most waits on the way.

Between the quests:

- Now and then something comes out of the bushes and asks you something about your old
  quests: put lines into order, find the missing word, or find the one sign that a gremlin
  changed in your own code.
- An apprentice asks you to explain a skill. Your sentence stays on its card.
- `dungeon` has five such rooms, once a day. `five` is for days with little time.
- `again` is a race with your first tries, and `plus` starts a cleared region with empty
  files. `challenge` gives you a code, so that a friend can race against you.
- After a long fight, `rest` at the campfire. Your next win gives more XP.

Your crab:

- It grows with your XP and gets a class from what you do. `me` shows it, `name` and
  `hat` change it, and `card` makes a picture for your GitHub page.
- `sky` has a star for every skill, as bright as your memory. `reef` grows with every win.
- The game writes your story into `.quest/chronicle.md`.
- `make bakery` starts a quest of your own and checks it, and `play bakery` plays it.
- Some days of the year are special, and some words have an answer.

### Improvements

- The whole game has a new look: two columns in a wide window, one in a narrow one, and a
  map that comes out of the fog. The crab has a new drawing.
- `skin` shows nine looks. Each one uses as many colors as its machine had.
- `s` shows your code next to our solution.
- Trophies have a page of their own, `trophies`, and your streak is on `me`.
- When you have won every quest, the game goes on: with the dungeon, races and quests of
  your own.
- Long code breaks at good places in a narrow window.
- Every output that a page shows is what the code really prints.

### Other Changes

- Drawings, films, colors, sounds and the voices of the crab are data in `starters/`. You can
  add a monster, a hat or a skin without Rust code.

## 0.6.0

Run `git pull` and `cargo run` to update. Your progress and your files stay.

### New Features

- A quest can ask for what it teaches. If your code is right but doesn't use it, the
  game says "Right result!" and names the word that is missing. More than 40 quests
  do this or have stricter checks now.

### Improvements

- You learn types first, and shadowing after that.
- If a quest gets a new number, your progress and your file go with it. The game
  tells you once.
- In The Last Dungeon, a check of the first quest is stricter. If it fails now, count
  with `chars().count()` in `parse`, not with `len()`.
- Nine solutions are simpler. They only use what a page has shown you before.
- Short sentences explain what had no explanation before, like `print!`, `const` and
  `unwrap()`.

### Bug Fixes

- Our solutions gave a wrong result for some input: two heroes with the same damage
  (boss of region 9), words on two lines (boss of region 10), a server error (23-6b)
  and letters like `é` (35-1).
- Four texts were wrong: the type of a number (30-6), the number of `?` (31-5), a
  command for PowerShell (cheat sheet 32) and "Nothing may panic" (boss of region 17).
- Five tasks didn't say which input can come: 3-6, 6-6b, 20-4b, 23-6 and 33-5.

## 0.5.0

Run `rustup update`, `git pull` and `cargo run` to update. Your progress stays, and
everything you solved stays solved.

### New Features

- Five new regions: The Mimic Vault (writing tests), The Labyrinth (algorithms),
  The Flooded Cellars (files and streams), The Weigh House (fast and light
  programs) and The Last Dungeon.
- The Last Dungeon is a super quest. You write a whole dungeon game, from the map
  to the save file, and then you play it.
- 59 new quests in all. Old regions got some too, about const generics, database
  rules, timeouts, clean shutdown, a web client of your own and a server that you
  open in your browser.
- Every boss has a fight of its own: a duel, a chase, a detective case, a storm,
  an opening night with 40 guests. The HP bar shows how good your code is.
- Every quest has a solution. Type `s` to see it, after the last hint or after you
  win. A test wins every quest with it, so we know that every quest can be won.
- Old quiz questions come back after some days, so that you don't forget the
  answers.
- The common compiler errors have a card. It says what the error means and what you
  can do.
- New commands: `go`, `skip`, `brief`, `why`, `solution`, `beasts` and `echo`. From
  the terminal: `cargo run -- go 9`, `cargo run -- check 3-2`, and `--home=DIR` for
  a second save.

### Improvements

- All texts are new, in simple English. Every quest starts with a short lesson, an
  example and a clear task. The code files have no comments anymore, only code.
- Hints are free. Before, a hint cost half of the XP. A win without a hint gives you
  extra XP, and you can win a quest again without one.
- Quizzes ask why something happens.
- The topics come in a better order. The map shows the way.
- You learn today's Rust. The lessons know Rust 1.101 and edition 2024: two `&mut`
  into one list, changing a list in place, `use<'a>`, `#[expect]`, trait upcasting,
  the type `!`, `assert_matches!` and many small helpers.
- 26 ranks up to the last regions, a trophy for each act, and torches that save
  your streak when you miss a day. Your rank may have a new name, your XP stays.
- An update removes old quest files, unless you changed them.

### Bug Fixes

- Saving any file of a quest starts a check. Before, the game watched only one file.
- The trophies for the first try work now. Before, the check at the start already
  counted as a try.
- If you close the game during a quiz, the quiz comes back the next time.
- If the game stops while it saves, your progress is not lost anymore.
- In quest 29-3, the call to `abs` in C was wrong for the smallest number.

### Breaking Changes

- The game needs Rust 1.101. Before, it was 1.88.
- Your streak needs one win a day, or one right answer to an old question. Before,
  it was enough to start the game.

### Dependencies

- All crates of the quests are on their newest versions, among them rand 0.10,
  itertools 0.16, reqwest 0.13, sqlx 0.9, toml 1 and rstest 0.29.

### Other Changes

- Quests are Markdown now. You can add one without touching the game's code.
- Region 26 is one project that grows over six quests. It was six copies before.
- The checks on GitHub have no double jobs anymore, and they cache the crates of
  the quests.

## 0.2.0

Run `git pull` and `cargo run` to update.

- Fixed quests that used stuff from later lessons. The lesson 1 boss
  needed `if` and loops, which only come in lesson 2. Went through all
  30 lessons and fixed the rest.
- Quests you haven't opened yet now update when you pull. Ones you
  already worked on are left alone. If there's a newer version, the
  quest tells you and `restore` gets it. Your old file goes to
  `.quest/backup/`.

## 0.1.0

First release.

- 208 quests in 30 lessons: core Rust (1-12), real crates (serde, clap,
  rayon, tokio, tracing, reqwest, axum, sqlx), a capstone project,
  macros, testing tools, unsafe and FFI, API design.
- Regions and bosses, XP, 23 ranks, achievements, daily streaks, combos
  and a bonus quiz after every quest.
- Checks on every save, with real compiler errors.
- Layout fits the terminal width. Plain mode for screen readers
  (`--plain` or `NO_COLOR=1`).
