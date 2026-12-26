---
skill: Binding values | `bind` sends the value apart from the SQL, so it can't break it.
uses: vault.rs
crates: sqlx tokio
---
# The Vault Opens

> The guild stores its heroes in a database. One day somebody wrote this as his name: `Bobby'); DROP TABLE heroes; --`. After that, all heroes were gone.

`sqlx` talks to SQLite, Postgres and MySQL. Here you use SQLite in memory: a real database, but no server and no file.

```rust
use sqlx::sqlite::SqlitePoolOptions;

# #[tokio::main]
# async fn main() -> Result<(), sqlx::Error> {
let pool = SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await?;
sqlx::query("CREATE TABLE ships (name TEXT, crew INTEGER)").execute(&pool).await?;

sqlx::query("INSERT INTO ships (name, crew) VALUES (?, ?)").bind("Argo").bind(50).execute(&pool).await?;

let ships: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM ships").fetch_one(&pool).await?;
println!("{ships}");
# Ok(())
# }
```

- A **pool** keeps some connections open, so that you can use them again.
- `?` is a gap, and `bind` fills it. The database gets the SQL and the value separately.
- `query_scalar` returns a single value. A whole number in SQLite is an `i64`.

**Never** make SQL with `format!`. A name like O'Brien breaks it. And with a name like Bobby's, somebody can run their own commands in your database. So `sqlx` doesn't accept such a text. With `AssertSqlSafe` around it you say: "I know that this text is safe."

## Task

1. `add_hero` uses `AssertSqlSafe`, but the text is not safe. Fix it.
2. `count` returns the number of heroes.

## Checks

```checks
#[tokio::test]
the_vault
    let pool = vault::open(TABLES).await;
    count(&pool).await.unwrap() == 0
    for (name, level) in [("Ferris", 12), ("O'Brien", 3), ("Bobby'); DROP TABLE heroes; --", 1)] {
        add_hero(&pool, name, level).await.unwrap();
    }
    count(&pool).await.unwrap() == 3
    let query = sqlx::query_scalar("SELECT name FROM heroes ORDER BY id");
    let names: Vec<String> = query.fetch_all(&pool).await.unwrap();
    names == ["Ferris", "O'Brien", "Bobby'); DROP TABLE heroes; --"]
```

## Hints

- `"INSERT INTO heroes (name, level) VALUES (?, ?)"`, with one `bind` for each `?`.
- `sqlx::query_scalar("SELECT COUNT(*) FROM heroes").fetch_one(pool).await`

## Solution

```diff src/lib.rs
 mod vault;

-use sqlx::{AssertSqlSafe, SqlitePool};
+use sqlx::SqlitePool;
@@
 pub async fn add_hero(pool: &SqlitePool, name: &str, level: i64) -> Result<(), sqlx::Error> {
-    let sql = format!("INSERT INTO heroes (name, level) VALUES ('{name}', {level})");
-    sqlx::query(AssertSqlSafe(sql)).execute(pool).await?;
+    let sql = "INSERT INTO heroes (name, level) VALUES (?, ?)";
+    sqlx::query(sql).bind(name).bind(level).execute(pool).await?;
@@
 pub async fn count(pool: &SqlitePool) -> Result<i64, sqlx::Error> {
-    todo!()
+    sqlx::query_scalar("SELECT COUNT(*) FROM heroes").fetch_one(pool).await
```

## Quiz

Why `?` with `bind`, and not `format!`?

- [ ] it's less typing
- [x] the value is never read as SQL, so it can't break or change the command
- [ ] `format!` can't write quotes
- [ ] only SQLite wants it

This attack is called **SQL injection**. It is old, but it still happens a lot.
