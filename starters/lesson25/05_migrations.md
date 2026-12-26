---
skill: Migrations | Every change of a table is a new SQL file with a number.
uses: vault.rs
crates: sqlx tokio
---
# Tables That Change

> Your tables change over the years. You write down every change, so that every database gets the same tables.

Write each change into its own SQL file, with a number. Such a file is called a **migration**:

```text
migrations/
    0001_heroes.sql
    0002_hero_level.sql
```

`sqlx::migrate!()` puts these files into your program. `.run(&pool)` runs all files that are new for this database, in order. The database stores a list of them, so you can call it at every start.

Two rules:

- Never change a file that has already run. `sqlx` sees this and stops with an error. Write a new file instead.
- The files are read when you **build**. The small `build.rs` tells cargo to look again when one changes.

## Task

1. `setup` runs the migrations.
2. Heroes get an inventory. Add a third file, `0003_items.sql`, that makes a table `items` with `id`, `hero_id` and `name`. An item must belong to a hero who exists.

## Checks

```checks
async fn applied(pool: &SqlitePool) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM _sqlx_migrations").fetch_one(pool).await.unwrap()
}

#[tokio::test]
migrations_run_once
    let pool = vault::open("").await;
    setup(&pool).await.unwrap();
    applied(&pool).await == 3
    setup(&pool).await.unwrap();
    applied(&pool).await == 3

#[tokio::test]
inventories
    let pool = vault::open("").await;
    setup(&pool).await.unwrap();
    let ferris = add_hero(&pool, "Ferris").await.unwrap();
    let level: i64 = sqlx::query_scalar("SELECT level FROM heroes").fetch_one(&pool).await.unwrap();
    level == 1
    add_item(&pool, ferris, "claw polish").await.unwrap();
    add_item(&pool, ferris, "tiny hat").await.unwrap();
    inventory(&pool, ferris).await.unwrap() == ["claw polish", "tiny hat"]
    assert!(add_item(&pool, 99, "ghost sword").await.is_err(), "items need a real hero");
```

## Hints

- `sqlx::migrate!().run(pool).await`
- The new file goes into the folder `migrations`, next to the other two.
- `CREATE TABLE items (id INTEGER PRIMARY KEY, hero_id INTEGER NOT NULL REFERENCES heroes(id), name TEXT NOT NULL);`

## Solution

```diff src/lib.rs
 pub async fn setup(pool: &SqlitePool) -> Result<(), sqlx::migrate::MigrateError> {
-    todo!()
+    sqlx::migrate!().run(pool).await
```

```diff migrations/0003_items.sql
+CREATE TABLE items (
+    id INTEGER PRIMARY KEY,
+    hero_id INTEGER NOT NULL REFERENCES heroes(id),
+    name TEXT NOT NULL
+);
```

## Quiz

A migration ran on the real server last month. Now you need one more column. What do you do?

- [ ] change the old file
- [x] add a new file
- [ ] delete the database
- [ ] change the table by hand

If you change an old file, the server and your PC have different tables.
