---
skill: The store | Only the store knows SQL. All others see your types.
package: guildboard
stage: 2
open: src/store.rs
crates: sqlx tokio
---
# Keep the Quests

> Last night the program stopped, and all quests were gone. Now you store them in a database.

The **store** keeps the quests in SQLite. Its functions use `Quest` and `NewQuest`. So the other parts never see SQL.

Three things are important here:

- **A private row type.** `QuestRow` knows how the table looks, `Quest` doesn't. `row.into()` turns one into the other. If the table changes, only this file changes.
- **The rules are in the domain.** Call `new.validate()?` and `quest.finish()?` here. Don't write the rules again.
- **Read, check and write in one transaction.** Without it, another request can finish the quest between your steps.

The filter can be missing. You can still use one query. Bind the `Option` twice:

```text
SELECT ... FROM quests WHERE ? IS NULL OR done = ? ORDER BY id
```

The table is in `src/schema.sql`. `include_str!` puts the text of a file into your program.

## Task

In `src/store.rs`, write `add`, `get`, `list` and `finish`. `list` is sorted by id. If a quest doesn't exist, return `BoardError::NotFound`.

## Checks

```checks
use domain::{BoardError, NewQuest, Quest};
use store::{AppError, Store};

async fn store() -> Store {
    Store::open("sqlite::memory:").await.unwrap()
}

fn new(title: &str, reward: i64) -> NewQuest {
    NewQuest { title: title.into(), reward }
}

fn titles(quests: Vec<Quest>) -> Vec<String> {
    quests.into_iter().map(|q| q.title).collect()
}

#[tokio::test]
adding_and_getting
    let s = store().await;
    let q = s.add(new("  Slay the slime ", 50)).await.unwrap();
    q == Quest { id: 1, title: "Slay the slime".into(), reward: 50, done: false }
    s.get(1).await.unwrap() == q
    matches!(s.get(9).await, Err(AppError::Board(BoardError::NotFound(9))))

#[tokio::test]
the_rules_still_apply
    let s = store().await;
    matches!(s.add(new("", 5)).await, Err(AppError::Board(BoardError::EmptyTitle)))
    matches!(s.add(new("x", -5)).await, Err(AppError::Board(BoardError::BadReward(-5))))
    s.list(None).await.unwrap().is_empty()

#[tokio::test]
listing_and_finishing
    let s = store().await;
    for (title, reward) in [("a", 10), ("b", 20), ("c", 30)] {
        s.add(new(title, reward)).await.unwrap();
    }
    s.finish(2).await.unwrap().done
    assert!(s.get(2).await.unwrap().done, "finish must be saved");
    matches!(s.finish(2).await, Err(AppError::Board(BoardError::AlreadyDone(2))))
    matches!(s.finish(9).await, Err(AppError::Board(BoardError::NotFound(9))))
    titles(s.list(None).await.unwrap()) == ["a", "b", "c"]
    titles(s.list(Some(true)).await.unwrap()) == ["b"]
    titles(s.list(Some(false)).await.unwrap()) == ["a", "c"]
```

## Hints

- `add`: first `let new = new.validate()?;`, then the `INSERT`. `last_insert_rowid()` is the id.
- `get`: `let row: Option<QuestRow> = sqlx::query_as("SELECT id, title, reward, done FROM quests WHERE id = ?").bind(id).fetch_optional(&self.pool).await?;` and `Ok(row.ok_or(BoardError::NotFound(id))?.into())`
- `list`: `.bind(done).bind(done)` and `rows.into_iter().map(Quest::from).collect()`
- `finish`: `let mut tx = self.pool.begin().await?;`, read the row, `let mut quest: Quest = ...; quest.finish()?;`, then `UPDATE quests SET done = TRUE WHERE id = ?` and `tx.commit().await?`

## Solution

```diff src/store.rs
 const SCHEMA: &str = include_str!("schema.sql");
+const ONE: &str = "SELECT id, title, reward, done FROM quests WHERE id = ?";
+const MANY: &str = "SELECT id, title, reward, done FROM quests WHERE ? IS NULL OR done = ? ORDER BY id";
@@
     pub async fn add(&self, new: NewQuest) -> Result<Quest, AppError> {
-        todo!()
+        let NewQuest { title, reward } = new.validate()?;
+        let insert = sqlx::query("INSERT INTO quests (title, reward) VALUES (?, ?)").bind(&title).bind(reward);
+        let id = insert.execute(&self.pool).await?.last_insert_rowid();
+        Ok(Quest { id, title, reward, done: false })
@@
     pub async fn get(&self, id: i64) -> Result<Quest, AppError> {
-        todo!()
+        let row: Option<QuestRow> = sqlx::query_as(ONE).bind(id).fetch_optional(&self.pool).await?;
+        Ok(row.ok_or(BoardError::NotFound(id))?.into())
@@
     pub async fn list(&self, done: Option<bool>) -> Result<Vec<Quest>, AppError> {
-        todo!()
+        let rows: Vec<QuestRow> = sqlx::query_as(MANY).bind(done).bind(done).fetch_all(&self.pool).await?;
+        Ok(rows.into_iter().map(Quest::from).collect())
@@
     pub async fn finish(&self, id: i64) -> Result<Quest, AppError> {
-        todo!()
+        let mut tx = self.pool.begin().await?;
+        let row: Option<QuestRow> = sqlx::query_as(ONE).bind(id).fetch_optional(&mut *tx).await?;
+        let mut quest: Quest = row.ok_or(BoardError::NotFound(id))?.into();
+        quest.finish()?;
+        sqlx::query("UPDATE quests SET done = TRUE WHERE id = ?").bind(id).execute(&mut *tx).await?;
+        tx.commit().await?;
+        Ok(quest)
```

## Quiz

The store reads into its own `QuestRow`, and not directly into `Quest`. Why?

- [ ] `FromRow` doesn't work with public structs
- [x] the domain stays free of `sqlx`, and a new column only changes the store
- [ ] it's faster
- [ ] `Quest` has no `Default`

It is a bit more code, but the rules don't depend on the database.
