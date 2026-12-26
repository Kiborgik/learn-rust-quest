---
skill: Planning again | If the world changes, look for the way again.
uses: labyrinth.rs
fight: score 100 rage
golden: with .is_some_and
---
# The Minotaur

> Something is behind the wall. It knows every corridor, because it lives here. And it is hungry.

```art
           .-.                                 .-.
          (   `-._                         _.-'   )
           \      `-.___...-----...___.-'      /
            '-._                             _.-'
                `-.    .-.         .-.    .-'
                   \  ( # )       ( # )  /
                    |  '-'         '-'  |
                    |                   |
                     \     .-----.     /
                      |   / o   o \   |
                      |  |   ___   |  |
                       \  \ ( O ) /  /
                        '-.'-----'.-'
                     __.-'|       |'-.__
                   /      '-------'      \
```

You don't walk yourself. You write a bot: `next_step` looks at the maze and returns the next step. Then the Minotaur moves. He takes the shortest way to you, but he rests every third turn. So you are a bit faster.

There are five mazes with 20 HP each. If you lose one, the log shows your way and the place where he caught you.

```text
###########
#H        #      H  you
#.#### ## #      M  the Minotaur
#.....M  E#      E  the exit
###########      .  your way
```

## Task

Get out of all five mazes.

| You can use | It is |
|---|---|
| `maze.hero`, `maze.bull`, `maze.exit` | places, with `x` and `y` |
| `maze.is_free(place)` | no wall there |
| `Step::WAYS` | North, East, South and West |
| `step.from(place)` | the place after this step |

The game calls `next_step` again in every turn. Your function can't remember anything. It only sees the maze as it is **now**.

## Checks

```checks
the_fight
    HP: labyrinth::rage(next_step)
```

## Hints

- Start the search from quest 33-6 at the **exit**. Then you know how far every place is from the exit. Go to the neighbor with the smallest number. This is enough for the first two mazes.
- Write a helper function: `fn distances(maze: &Maze, start: Place, closed: impl Fn(Place) -> bool) -> HashMap<Place, u32>`
- In the other mazes, the shortest way goes past the Minotaur, and he catches you. So first search from the **bull**. Then treat all places that are 2 steps or less away from him like walls, and search from the exit.
- If this search doesn't reach your own place, try it again with 1 step. If it still doesn't, only close the place of the bull.

## Solution

```diff
 mod labyrinth;

-use labyrinth::{Maze, Step};
+use labyrinth::{Maze, Place, Step};
+use std::collections::{HashMap, VecDeque};

+fn distances(maze: &Maze, start: Place, closed: impl Fn(Place) -> bool) -> HashMap<Place, u32> {
+    let mut steps = HashMap::from([(start, 0)]);
+    let mut queue = VecDeque::from([start]);
+    while let Some(place) = queue.pop_front() {
+        for next in Step::WAYS.map(|way| way.from(place)) {
+            if maze.is_free(next) && !closed(next) && !steps.contains_key(&next) {
+                steps.insert(next, steps[&place] + 1);
+                queue.push_back(next);
+            }
+        }
+    }
+    steps
+}
+
 fn next_step(maze: &Maze) -> Step {
-    Step::East
+    let bull = distances(maze, maze.bull, |_| false);
+    for danger in [2, 1, 0] {
+        let closed = |place| bull.get(&place).is_some_and(|steps| *steps <= danger);
+        let exit = distances(maze, maze.exit, closed);
+        if exit.contains_key(&maze.hero) {
+            let ways = Step::WAYS.into_iter().filter(|way| exit.contains_key(&way.from(maze.hero)));
+            return ways.min_by_key(|way| exit[&way.from(maze.hero)]).unwrap_or(Step::Wait);
+        }
+    }
+    Step::Wait
```

## Quiz

Your bot searches the whole way again in every turn. Is this necessary?

- [ ] no, one search at the start is enough
- [x] yes, because the bull moves, and then the old way can lead to him
- [ ] no, the compiler removes it
- [ ] yes, because the size of the maze changes

If something in the maze moves, your old way can be wrong. In a small maze, a new search only takes microseconds.
