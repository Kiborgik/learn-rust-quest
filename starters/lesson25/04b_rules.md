---
skill: Rules in the database | `UNIQUE` and `CHECK` also hold for two requests at once.
uses: vault.rs
crates: sqlx thiserror tokio
---
# The Vault Says No

> The database says: "UNIQUE constraint failed: heroes.name". But the user should read: "This name is taken."

Write the rules into the database. Then they also work if two requests come at the same time:

| Rule | Means |
|---|---|
| `UNIQUE` | no value twice |
| `REFERENCES heroes(id)` | that hero has to exist |
| `CHECK (gold >= 0)` | this must be true |

If a change breaks a rule, you get an error. You can ask which rule it was, and return your own error:

```rust
# use sqlx::sqlite::SqlitePoolOptions;
# #[tokio::main]
# async fn main() -> Result<(), sqlx::Error> {
# let pool = SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await?;
# sqlx::raw_sql("CREATE TABLE ships (name TEXT UNIQUE); INSERT INTO ships VALUES ('Argo')").execute(&pool).await?;
match sqlx::query("INSERT INTO ships (name) VALUES (?)").bind("Argo").execute(&pool).await {
    Ok(_) => println!("welcome"),
    Err(sqlx::Error::Database(error)) if error.is_unique_violation() => println!("that name is taken"),
    Err(error) => return Err(error),
}
# Ok(())
# }
```

There are also `is_foreign_key_violation()` and `is_check_violation()`.

In `StoreError`, the line `#[error(transparent)]` means: for all other errors, show the message of the database.

## Task

1. `add_hero`: if the name is taken, return `Duplicate` with the name.
2. `give_item`: if there's no such hero, return `NotFound` with the id.

## Checks

```checks
#[tokio::test]
no_two_heroes_with_one_name
    let pool = vault::open(TABLES).await;
    add_hero(&pool, "Ferris").await.unwrap() == 1
    let error = add_hero(&pool, "Ferris").await.unwrap_err();
    println!("{error:?}");
    matches!(error, StoreError::Duplicate(name) if name == "Ferris")
    add_hero(&pool, "Lumi").await.is_ok()

#[tokio::test]
no_items_without_a_hero
    let pool = vault::open(TABLES).await;
    let ferris = add_hero(&pool, "Ferris").await.unwrap();
    give_item(&pool, ferris, "tiny hat").await.unwrap();
    let error = give_item(&pool, 42, "cursed ring").await.unwrap_err();
    println!("{error:?}");
    matches!(error, StoreError::NotFound(42))
```

## Hints

- A `match` on the result of `.execute(pool).await`, with three arms like above.
- `Ok(done) => Ok(done.last_insert_rowid()),` and at the end `Err(error) => Err(error.into()),`
- `Err(sqlx::Error::Database(error)) if error.is_foreign_key_violation() => Err(StoreError::NotFound(hero)),`

## Solution

```diff src/lib.rs
 pub async fn add_hero(pool: &SqlitePool, name: &str) -> Result<i64, StoreError> {
-    let done = sqlx::query("INSERT INTO heroes (name) VALUES (?)").bind(name).execute(pool).await?;
-    Ok(done.last_insert_rowid())
+    match sqlx::query("INSERT INTO heroes (name) VALUES (?)").bind(name).execute(pool).await {
+        Ok(done) => Ok(done.last_insert_rowid()),
+        Err(sqlx::Error::Database(error)) if error.is_unique_violation() => {
+            Err(StoreError::Duplicate(name.to_string()))
+        }
+        Err(error) => Err(error.into()),
+    }
@@
 pub async fn give_item(pool: &SqlitePool, hero: i64, item: &str) -> Result<(), StoreError> {
-    sqlx::query("INSERT INTO items (name, hero) VALUES (?, ?)").bind(item).bind(hero).execute(pool).await?;
-    Ok(())
+    match vault::change(pool, "INSERT INTO items (name, hero) VALUES (?, ?)", item, hero).await {
+        Ok(_) => Ok(()),
+        Err(sqlx::Error::Database(error)) if error.is_foreign_key_violation() => Err(StoreError::NotFound(hero)),
+        Err(error) => Err(error.into()),
+    }
```

## Quiz

Why don't you first ask if the name exists, and then insert it?

- [ ] it's one line longer
- [x] somebody else can take the name between your two steps
- [ ] `SELECT` is slow
- [ ] SQLite can't do both

The database checks and inserts in **one** step. So no other request can come in between.
