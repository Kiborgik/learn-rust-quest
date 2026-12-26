---
skill: Useful logs | Log ids, numbers and states, and never a secret.
crates: tracing tracing-subscriber
uses: capture.rs castle.rs
fight: phases 2 shadows
---
# The Silent Saboteur

> There should be 474 gold in the vault. This morning there are only 460. The log is empty, so nobody knows why.

```art
            |  |  |  |  |  |  |  |  |
          __|__|__|__|__|__|__|__|__|__
         |    ____                ____  |
         |   |    |    .----.    |    | |
         |   |    |   /      \   |    | |
         |   |____|  |  -  -  |  |____| |
         |            \      /          |
         |        .----'----'----.      |
         |       /  ..  shhh  ..  \     |
         |      |   ||        ||   |    |
         |   $  |   ||        ||   |    |
         |______|___||________||___|____|
             $       ''   $    ''
```

This time you are a detective. Six servants each carry 100 gold through twenty rooms. Every room takes a small toll. But one servant loses **more** than the toll, in three rooms.

First you write a log. Then you read it and find the thief.

## Task

**Phase 1, the log.** Write the log in `night`.

- Everything that a servant does is in a span `servant` with the field `name`.
- For every theft there is exactly **one** warning, with the fields `room` and `missing`. The normal toll is `castle::toll(room)`. `missing` is the gold that is gone on top of it.
- The captain reads only warnings, and she stops after five. So don't write a warning for every room.

**Phase 2, the name.** Read your own log. Then change `SABOTEUR` and `ROBBED_ROOMS`.

## Checks

```checks
use capture::capture;

fn warnings() -> Vec<String> {
    let book = capture(|| {
        night();
    });
    let found: Vec<String> = book.lines().filter(|line| line.contains("WARN")).map(str::to_string).collect();
    println!("The captain finds {} warnings and reads the first five:", found.len());
    found.iter().take(5).for_each(|line| println!("{line}"));
    found
}

phase_1_one_warning_per_theft
    warnings().len() == 3

phase_1_who_where_and_how_much
    let found = warnings();
    !found.is_empty()
    found.iter().all(|line| line.contains("servant{name="))
    found.iter().all(|line| line.contains("room=") && line.contains("missing="))

phase_1_the_gold_stays_the_same
    night() == 460

phase_2_the_name
    warnings();
    println!("Now compare them with SABOTEUR and ROBBED_ROOMS.");
    castle::caught(SABOTEUR, &ROBBED_ROOMS)
```

## Hints

- `let span = info_span!("servant", name = %name); let _guard = span.enter();` at the start of the outer loop.
- Store the gold from before: `let before = gold;`. After the room there should be `before - toll(room)`.
- `let missing = before - toll(room) - gold;` and `if missing > 0 { warn!(room, missing, "gold is gone"); }`
- You see the three warnings in the result of the check. They show the name and the rooms.

## Solution

```diff src/lib.rs
 mod castle;

-use castle::{ROOMS, SERVANTS, walk};
+use castle::{ROOMS, SERVANTS, toll, walk};
+use tracing::{info_span, warn};

-pub const SABOTEUR: &str = "nobody";
-pub const ROBBED_ROOMS: [u32; 3] = [0, 0, 0];
+pub const SABOTEUR: &str = "Fay";
+pub const ROBBED_ROOMS: [u32; 3] = [2, 14, 16];
@@
 pub fn night() -> u32 {
     let mut vault = 0;
     for name in SERVANTS {
+        let span = info_span!("servant", name = %name);
+        let _guard = span.enter();
         let mut gold = 100;
         for room in 1..=ROOMS {
+            let before = gold;
             gold = walk(name, room, gold);
+            let missing = before - toll(room) - gold;
+            if missing > 0 {
+                warn!(room, missing, "gold is gone");
+            }
```

## Quiz

What belongs into a log?

- [ ] passwords, so that you can test logins
- [x] ids, numbers, states and errors, and never a secret
- [ ] everything, all the time
- [ ] only errors

Three good lines were enough to find the thief. In a thousand lines, nobody would have seen them.
