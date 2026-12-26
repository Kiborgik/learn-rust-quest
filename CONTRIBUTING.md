# Contributing

Thanks for helping. A report about an unclear quest is worth as much as code.

## Setup

```sh
cargo run                                  # play
cargo run -- --home=target/try             # play with a save of its own
cargo test                                 # quick checks
cargo test -- --include-ignored            # also builds and wins every quest
cargo test --config "env.REGION='6'" -- --ignored can_be_won    # only region 6
cargo fmt && cargo clippy --all-targets -- -D warnings
```

The slow tests build in `target/test-home`. It can grow to more than
10 GB, and `cargo clean` deletes it.

On GitHub, the quick checks run on Linux and Windows. The slow ones run on Linux
when the content changes, and once a week on both.

The game uses only the standard library. Please keep it that way.

## Where things are

| Folder | What it does |
|---|---|
| `starters/` | all content: the map, the briefs with their solutions, the broken code |
| `src/world/` | reads the content |
| `src/files/` | makes the player's `exercises/` from it, updates, restores, backs up |
| `src/check/` | builds and runs a quest, reads the result, works out a boss's HP, gives the seals |
| `src/drill/` | makes and judges the small questions between two quests |
| `src/player/` | the save, XP, ranks, trophies, echoes, classes, gifts |
| `src/game/` | the loop and the commands |
| `src/scene/` | the films: the run, the duel, the bosses, the reef |
| `src/view/` | the pages |
| `src/ui/` | skins, columns, the canvas, Markdown in the terminal, sound |

Content is data. You can write a whole region without touching `src/`. The same is true for
everything else that is text or a drawing. Each file explains itself at its top.

| File in `starters/` | What is in it |
|---|---|
| `bestiary.md`, `films.md` | the monster of each compiler error, and the film that explains it |
| `art.md`, `skins.md`, `tunes.md` | drawings, colors and sounds |
| `words.md`, `voices.md`, `chronicle.md` | what the game, the crab and the story say |
| `sky.md` | the figure of each region in the night sky |
| `code.md` | the piece of `src/` that the game shows after each region |
| `facts.md` | true stories for the chests. Read the source before you add one |
| `classes.md`, `gremlin.md` | what makes a class, and which signs the gremlin swaps |
| `seasons.md`, `secrets.md` | special days and secret words |
| `editors.md` | how `o` opens a file |
| `template.md` | the first version of an own quest |

Everything in this repo is our own work. Please don't copy code, texts or drawings from
other projects, not even if their license allows it.

## Write a quest

A quest is two files next to each other in `starters/lessonNN/`:

- `03_topic.md` is the **brief**: story, lesson, task, checks, hints, solution, quiz.
- `03_topic.rs` is the broken code. No tests and no comments in it.

If a quest needs several files, a folder `03_topic/` takes the place of the
`.rs` file. The game writes its `Cargo.toml`. The boss has `boss` at the end of
its name and comes last.

A brief looks like this:

````text
---
skill: Doubling | A function gives back its last line.
crates: rand
---
# The Title

> The story. One or two easy sentences.

The lesson. Short, with an example the player can run.

## Task

What to do.

## Checks

```checks
the_name_of_a_test
    double(4) == 8
    !is_empty("x")
```

## Hints

- The direction.
- Almost the answer.

## Solution

```diff
 fn double(n: i32) -> i32 {
-    n
+    n * 2
```

## Quiz

A question that starts with "why" or "what happens"?

- [ ] a mistake that people really make
- [x] the right answer
- [ ] another mistake

Why it is so.

## Victory

Optional. What the player reads after the win.
````

A line that starts with `#` and a space inside a Rust example is compiled, but
the player doesn't see it. rustdoc does the same.

### Checks

If a program prints something, put the expected text into the task, in a code
block with the tag `output`. That's all it needs. For everything else there is a
small language that becomes Rust tests:

| You write | The player gets |
|---|---|
| a name alone on a line | a test with that name |
| `a == b` or `a != b` | `assert_eq!` or `assert_ne!` |
| `matches!(a, Some(_))` | `assert_matches!`, which shows what came instead |
| any other expression | `assert!` |
| a statement with `;`, a loop, an item | the same code |
| `HP: expression` | the boss has that much HP left, and 0 wins |
| `#[tokio::test]` above a name | an async test |
| code without indentation | the same code, next to the tests |

### Solution

It only has the lines that change. A line with `-` is removed, and a line with `+`
is new. A line that starts with a space stays. It only helps to find the place.

- Each part must fit exactly one place in the file.
- Write a line with `@@` between two places.
- In a package, name the file: ```` ```diff src/forge.rs ````. A new file has only
  lines with `+`.

The slow test wins every quest with its solution, and the compiler must have no
warning left. So we know that every quest can be won. Players can open the
solution after the last hint, or after they win.

### Settings

They stand between two `---` lines at the top of the brief.

| Setting | Meaning |
|---|---|
| `skill: Name \| sentence` | what the quest teaches: a name and one sentence. Every quest needs it |
| `golden: with .rev()` | the golden goal. `without .clone()` works, too. If you say nothing, it is "not longer than our solution" |
| `open: src/forge.rs` | the file the player opens. Packages open `src/lib.rs` if you say nothing |
| `uses: sky.rs tally.rs` | files from `starters/shared/` that go next to the code |
| `crates: serde toml` | crates from `starters/crates.toml` |
| `test crates: rstest` | the same, only for tests |
| `tests: tests/api.rs` | puts the checks into a file of their own |
| `ban: .clone(), for * in` | code that must not appear in the solution |
| `must: rename, sync_all or sync_data` | code that the player has to add. `or` gives a choice, and the page has to name the first word |
| `package: dungeon` | several quests share this package |
| `stage: 3` | the third quest of that package. Checks of earlier stages must stay green |
| `fight: score 100 rage` | how a boss loses HP |

### Bosses

A boss needs a picture, in a code block with the tag `art`, and a fight of its
own. The last word of `fight:` is the unit, and no two bosses share one.

| Fight | HP |
|---|---|
| `tests heads` | one per failing test. With `ban`, also one per banned word |
| `errors scales` | one per compiler error |
| `lines lies` | one per wrong line of output |
| `phases 3 rounds` | one per phase. Tests are named `phase_1_...`, `phase_2_...` |
| `score 100 rage` | what the test `the_fight` reports with `HP:` |

Think of a situation first, then of the fight: a duel, a chase, a detective case,
a storm. If it is like the last boss, look for another idea.

## Rules

- A quest **fails as shipped**, and its solution wins. The brief teaches everything
  that you need for it.
- A solution only uses methods and macros that this page or an earlier one has shown.
  A test looks for that.
- The example in the lesson has another theme than the task. If not, people only
  copy it.
- Teach the newest stable Rust. When a release comes out, read its notes. Is there
  a better way now? Then change the lesson, the hints and the cheat sheet.
- No comments in the code. Write it into the brief. There are two exceptions, because
  comments are the lesson there: the doc comments in quest 13-6, and `// SAFETY:` and
  `# Safety` in the examples and solutions of region 29.
- Checks are the same every time. No internet, no `HashMap` order. Count
  something instead of measuring time. If it has to be time, leave a lot of room.
- The name of a check says in plain words what should happen. The player reads it
  when the check fails.
- A check never has the name of the function it calls. It would hide it, and the
  quest could not be won. A test looks for that.
- When a check has a limit, print it: `{looks} looks. 50 are allowed.`
- Helpers that several quests need go to `starters/shared/`, once.
- 2 to 4 hints. The last one is almost the answer.
- A quiz has 3 to 6 options. They get shuffled, so no "all of the above".
- If a quiz asks "What does this print?", the right answer is exactly what the code prints.
  The slow test runs it. It also runs every example that has an `output` block below it.
- Run rustfmt on your code. `rustfmt.toml` sets the width.

## Style

Many players don't speak English as their first language. So write for them:

- Short sentences with one idea each, and common words in their normal meaning.
- Say who does what: "Rust frees the value", not "it is gone".
- Explain a Rust word once, in bold, and then use it. `lifetime`, `slice` and
  `trait` are fine. A nickname for them is not.
- No sayings, no riddles, no metaphors, no em dashes.
- The task says what a function returns, also in the special cases.
- Compare with other languages where it helps.

Two good guides:
[Write for a global audience](https://developers.google.com/style/translation) and
[Signs of AI writing](https://en.wikipedia.org/wiki/Wikipedia:Signs_of_AI_writing).

## A quest for a friend

If you only want a quest of your own, type `make bakery` in the game. You get one file in
`my-quests/`, with the broken code in a section `## Code`. `make bakery` checks it, and
`play bakery` plays it. If it is good, send it to us: move the code into a `.rs` file next to
the brief.

## Add a region

1. Make `starters/lessonNN/` with the next free number. Never renumber a
   region. The number is part of saved games.
2. Write its quests and a `README.md`, the cheat sheet.
3. Add one row to `starters/world.md`, where the region belongs in the journey.
   The order there is the order of the game. Then add a figure to `starters/sky.md` and a
   row to `starters/code.md`. A test says what is missing.
4. Run the slow test for your region, see [Setup](#setup). If the compiler shows an
   error that has no card yet, the test names it. Add the card to
   `starters/bestiary.md`.
5. Play it from start to end with `cargo run -- --home=target/try go NN`.

## Change a quest

Just change it. The game remembers which version each file came from. After a
`git pull` it replaces every file that the player hasn't changed, removes files
that are no longer part of the game, and offers `restore` for the rest.
`src/starter_hashes.txt` lists the files of the first releases, which had no
such memory. The list is complete, don't add to it.

If another order is better, give a quest a new number, but keep its name. Saves and
files find it by the name. This only works for quests of one file. Folders and
regions keep their number.

The numbers in `starters/crates.toml` are the versions that were tested. New
players get the newest crates that fit. Everybody else keeps the ones in their
`exercises/Cargo.lock` until a number here asks for more, so raise them now and
then. Dependabot can't read this file. The weekly run on GitHub builds every
quest with the newest crates that fit.

XP and ranks are in `src/player/rewards.rs`, trophies in `src/player/awards.rs`.

## Why the game teaches like this

| In the game | Because | Source |
|---|---|---|
| read an example, fix something small, then write | pupils taught this way did better in the final test than a control group | [PRIMM study](https://eric.ed.gov/?id=EJ1217966) |
| quizzes ask "why", and wrong answers are real mistakes | in the Rust book, "why does it not compile?" was a better question than "does it compile?" | [Profiling Programming Language Learning](https://cel.cs.brown.edu/paper/profiling-pl-learning/) |
| ownership comes in many small steps | many readers of the Rust book quit there | [the same study](https://arxiv.org/html/2401.01257v1) |
| old questions come back after 1, 3, 7, 14 days | spaced recall clearly helped in two of nine courses, and it costs little | [nine STEM courses](https://link.springer.com/article/10.1186/s40594-024-00468-5) |
| a win without a hint gives extra XP | pupils who asked for a hint before their first try learned less. This shows a link, not a cause | [Revisiting the Hint Button](https://www.cs.cmu.edu/afs/cs.cmu.edu/Web/People/bmclaren/pubs/AnEtAl-RevisitingTheHintButton-LAK2026.pdf) |
| a hint costs nothing | a blog says that players of World of Warcraft hated a penalty, and liked the same rule as a bonus | [Framing and the rest system](https://www.psychologyofgames.com/2010/03/framing-and-world-of-warcrafts-rest-system/) |
| you can see our solution after you win | Rustlings does this, so that people can compare their solution with a good one | [Rustlings changelog](https://github.com/rust-lang/rustlings/blob/main/CHANGELOG.md) |
| fireworks only for a win, and every other film explains something | feedback tied to success motivated players more, louder feedback motivated them less | [How does juicy game feedback motivate?](https://spiral.imperial.ac.uk/entities/publication/253c32f5-d124-4a23-88b5-9aaaf114608d) |
| you put mixed lines into the right order | students who ordered the lines of a proof learned as much as others who wrote it from scratch, in far less time | [Proof Blocks](https://arxiv.org/abs/2211.09609) |
| a campfire after a long fight | in many experiments it helped to put a problem aside for a while | [Does incubation enhance problem solving?](https://eprints.lancs.ac.uk/id/eprint/56211) |
| story, XP and trophies | game elements have a small, positive effect on learning | [meta-analysis](https://link.springer.com/article/10.1007/s10648-019-09498-w) |
| one win a day keeps the streak | more people came back when Duolingo made one lesson a day enough | [Improving the streak](https://blog.duolingo.com/improving-the-streak) |
| up to 2 torches save a streak | with two streak freezes, slightly more people learned each day | [The streak and habits](https://blog.duolingo.com/how-duolingo-streak-builds-habit/) |
| a region shows an idea, uses it in new ways, and ends with a boss | Nintendo builds the levels of Mario games like this | [Super Mario 3D World](https://www.engadget.com/2015/03/17/super-mario-3d-world-design/) |
