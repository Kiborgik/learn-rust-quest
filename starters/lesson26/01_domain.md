---
skill: The domain | Types and rules come first, without database or network.
package: guildboard
stage: 1
open: src/domain.rs
crates: serde serde_json thiserror
---
# First the Rules

> The guild wants a quest board. "Build all of it," they say. "We open on Friday." First you write down the rules.

This region is **one** program, `guildboard`. Each quest adds one part to the same project, and uses the code that you wrote before:

```text
      cli                        server
       |                           |
     client  ------ HTTP ------>  api
                                   |
                                 store
                                   |
                domain   (the rules, for everybody)
```

You start with the **domain**: the types and the rules. There is no database, no network and no async in it. All other parts use it.

So it is easy to test.

## Task

In `src/domain.rs`:

1. `validate` removes the spaces around the title. If there is no title, return `EmptyTitle`. If the reward isn't 1 to `MAX_REWARD`, return `BadReward`.
2. `finish` marks the quest as done and returns the reward. If it is done already, return `AlreadyDone`.
3. `Summary::of` counts what is open and what is done. Done quests add to `gold_paid`, open ones to `gold_waiting`.

## Checks

```checks
use domain::{BoardError, MAX_REWARD, NewQuest, Quest, Summary};

fn new(title: &str, reward: i64) -> NewQuest {
    NewQuest { title: title.into(), reward }
}

fn quest(id: i64, reward: i64, done: bool) -> Quest {
    Quest { id, title: format!("quest {id}"), reward, done }
}

validating
    new("  Slay the slime ", 50).validate() == Ok(new("Slay the slime", 50))
    new("   ", 50).validate() == Err(BoardError::EmptyTitle)
    new("Free work", 0).validate() == Err(BoardError::BadReward(0))
    new("Too rich", 5000).validate() == Err(BoardError::BadReward(5000))
    new("Max", MAX_REWARD).validate().is_ok()

messages
    BoardError::BadReward(0).to_string() == "reward must be 1..=1000 gold, got 0"

finishing
    let mut q = quest(3, 40, false);
    q.finish() == Ok(40)
    q.done
    q.finish() == Err(BoardError::AlreadyDone(3))

summary
    let quests = [quest(1, 10, true), quest(2, 20, false), quest(3, 30, true), quest(4, 5, false)];
    let s = Summary::of(&quests);
    s == Summary { open: 2, done: 2, gold_paid: 40, gold_waiting: 25 }
    Summary::of(&[]) == Summary::default()

json_shape
    let json = serde_json::to_value(quest(1, 10, false)).unwrap();
    json == serde_json::json!({"id": 1, "title": "quest 1", "reward": 10, "done": false})
```

## Hints

- `let title = self.title.trim();` and `if title.is_empty() { return Err(BoardError::EmptyTitle); }`
- `if !(1..=MAX_REWARD).contains(&self.reward) { return Err(BoardError::BadReward(self.reward)); }`
- Start with `let mut summary = Summary::default();` and go through the quests.

## Solution

```diff src/domain.rs
     pub fn validate(self) -> Result<NewQuest, BoardError> {
-        todo!()
+        let title = self.title.trim();
+        if title.is_empty() {
+            return Err(BoardError::EmptyTitle);
+        }
+        if !(1..=MAX_REWARD).contains(&self.reward) {
+            return Err(BoardError::BadReward(self.reward));
+        }
+        Ok(NewQuest { title: title.to_string(), reward: self.reward })
@@
     pub fn finish(&mut self) -> Result<i64, BoardError> {
-        todo!()
+        if self.done {
+            return Err(BoardError::AlreadyDone(self.id));
+        }
+        self.done = true;
+        Ok(self.reward)
@@
     pub fn of(quests: &[Quest]) -> Summary {
-        todo!()
+        let mut summary = Summary::default();
+        for quest in quests {
+            if quest.done {
+                summary.done += 1;
+                summary.gold_paid += quest.reward;
+            } else {
+                summary.open += 1;
+                summary.gold_waiting += quest.reward;
+            }
+        }
+        summary
```

## Quiz

Why keep the rules free of database and network code?

- [ ] it builds faster
- [x] you can test them alone, and every layer uses the same ones
- [ ] `serde` and `sqlx` don't work together
- [ ] Rust needs it

One day you may change the database or the web framework. The rules stay the same.
