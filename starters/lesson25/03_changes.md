---
skill: Rows affected | Without a `WHERE`, a change hits every row.
uses: vault.rs
crates: sqlx tokio
---
# Change and Delete

> One hero reached level 13. The clerk changed the database. Now **all** heroes are level 13, even the cook.

`execute` tells you what happened:

```rust
# use sqlx::sqlite::SqlitePoolOptions;
# #[tokio::main]
# async fn main() -> Result<(), sqlx::Error> {
# let pool = SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await?;
# sqlx::query("CREATE TABLE ships (id INTEGER PRIMARY KEY, name TEXT)").execute(&pool).await?;
let done = sqlx::query("INSERT INTO ships (name) VALUES (?)").bind("Argo").execute(&pool).await?;
let id = done.last_insert_rowid();

let done = sqlx::query("UPDATE ships SET name = ? WHERE id = ?").bind("Argo II").bind(id).execute(&pool).await?;
println!("{} changed", done.rows_affected());

let done = sqlx::query("DELETE FROM ships WHERE id = ?").bind(99).execute(&pool).await?;
println!("{} deleted", done.rows_affected());
# Ok(())
# }
```

```output
1 changed
0 deleted
```

An `UPDATE` or `DELETE` without `WHERE` changes **every** row. The database doesn't ask you first.

## Task

1. `create` adds a hero with level 1 and returns the new id.
2. `level_up` should change only **one** hero. If this hero doesn't exist, return `false`.
3. `retire` deletes a hero, and returns `true` if there was one.

## Checks

```checks
async fn guild() -> SqlitePool {
    let pool = vault::open(TABLES).await;
    for (id, name) in [(1, "Ferris"), (2, "Lumi")] {
        assert_eq!(create(&pool, name).await.unwrap(), id);
    }
    pool
}

async fn levels(pool: &SqlitePool) -> Vec<(String, i64)> {
    sqlx::query_as("SELECT name, level FROM heroes ORDER BY id").fetch_all(pool).await.unwrap()
}

#[tokio::test]
creating
    levels(&guild().await).await == [("Ferris".into(), 1), ("Lumi".into(), 1)]

#[tokio::test]
leveling
    let pool = guild().await;
    level_up(&pool, 1).await.unwrap()
    level_up(&pool, 1).await.unwrap()
    !level_up(&pool, 99).await.unwrap()
    levels(&pool).await == [("Ferris".into(), 3), ("Lumi".into(), 1)]

#[tokio::test]
retiring
    let pool = guild().await;
    retire(&pool, 1).await.unwrap()
    !retire(&pool, 1).await.unwrap()
    levels(&pool).await == [("Lumi".into(), 1)]
```

## Hints

- `.execute(pool).await?.last_insert_rowid()`
- `"UPDATE heroes SET level = level + 1 WHERE id = ?"`, and don't forget the `bind`.
- `"DELETE FROM heroes WHERE id = ?"` and `Ok(done.rows_affected() > 0)`

## Solution

```diff src/lib.rs
 pub async fn create(pool: &SqlitePool, name: &str) -> Result<i64, sqlx::Error> {
-    todo!()
+    let sql = "INSERT INTO heroes (name, level) VALUES (?, 1)";
+    Ok(sqlx::query(sql).bind(name).execute(pool).await?.last_insert_rowid())
@@
 pub async fn level_up(pool: &SqlitePool, id: i64) -> Result<bool, sqlx::Error> {
-    let done = sqlx::query("UPDATE heroes SET level = level + 1").execute(pool).await?;
+    let done = sqlx::query("UPDATE heroes SET level = level + 1 WHERE id = ?").bind(id).execute(pool).await?;
@@
 pub async fn retire(pool: &SqlitePool, id: i64) -> Result<bool, sqlx::Error> {
-    todo!()
+    let done = sqlx::query("DELETE FROM heroes WHERE id = ?").bind(id).execute(pool).await?;
+    Ok(done.rows_affected() > 0)
```

## Quiz

`UPDATE ... WHERE id = 99`, but there is no 99. What happens?

- [ ] an error
- [x] all is fine, and 0 rows were changed
- [ ] a new row is made
- [ ] a panic

For a database, this is not an error. If you need to know it, look at `rows_affected`.
