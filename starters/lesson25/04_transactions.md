---
skill: Transactions | Only `commit` stores the changes: all of them or none.
uses: vault.rs
crates: anyhow sqlx tokio
---
# All or Nothing

> The bank of the guild has a problem. If a transfer stops in the middle, there is suddenly more gold than before.

Some changes belong together. You take gold from one hero **and** give it to another one. If only one half happens, the numbers are wrong. For this there are **transactions**:

```rust
# use sqlx::sqlite::SqlitePoolOptions;
# #[tokio::main]
# async fn main() -> Result<(), sqlx::Error> {
# let pool = SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await?;
# sqlx::raw_sql("CREATE TABLE ships (name TEXT, crew INTEGER); INSERT INTO ships VALUES ('Argo', 50), ('Tub', 1)").execute(&pool).await?;
let mut tx = pool.begin().await?;
sqlx::query("UPDATE ships SET crew = crew - 5 WHERE name = 'Argo'").execute(&mut *tx).await?;
sqlx::query("UPDATE ships SET crew = crew + 5 WHERE name = 'Tub'").execute(&mut *tx).await?;
tx.commit().await?;
# Ok(())
# }
```

- Use `&mut *tx` for every query, and not the pool.
- Only `commit` stores the changes.
- If Rust drops `tx` before the `commit`, the database undoes **all** changes. This also happens after a `return` or a `?`.

In `vault.rs` there is a small helper. `change(db, sql, first, second)` fills two gaps, runs the command and returns the number of changed rows. `db` can be the pool **or** `&mut *tx`.

The table has a rule: `CHECK (gold >= 0)`. If the gold would be below 0, the database returns an error.

## Task

`transfer` can make new gold out of nothing. It also "works" if a hero doesn't exist. Do both changes or none. If one of the two heroes doesn't exist, return an error.

## Checks

```checks
async fn gold(pool: &SqlitePool) -> Vec<i64> {
    sqlx::query_scalar("SELECT gold FROM heroes ORDER BY id").fetch_all(pool).await.unwrap()
}

#[tokio::test]
fair_trade
    let pool = vault::open(TABLES).await;
    transfer(&pool, 1, 2, 30).await.unwrap();
    gold(&pool).await == [70, 50]

#[tokio::test]
no_gold_from_nothing
    let pool = vault::open(TABLES).await;
    transfer(&pool, 2, 1, 500).await.is_err()
    gold(&pool).await == [100, 20]

#[tokio::test]
both_heroes_must_exist
    let pool = vault::open(TABLES).await;
    transfer(&pool, 1, 9, 10).await.is_err()
    transfer(&pool, 9, 1, 10).await.is_err()
    gold(&pool).await == [100, 20]
```

## Hints

- `let mut tx = pool.begin().await?;` and `change(&mut *tx, ...)` for both.
- `change` returns 0 if there is no such hero. Check **both**, and `bail!`.
- At the end: `tx.commit().await?;`

## Solution

```diff src/lib.rs
 pub async fn transfer(pool: &SqlitePool, from: i64, to: i64, amount: i64) -> Result<()> {
-    if change(pool, "UPDATE heroes SET gold = gold + ? WHERE id = ?", amount, to).await? == 0 {
-        bail!("no hero {to}");
+    let mut tx = pool.begin().await?;
+    let given = change(&mut *tx, "UPDATE heroes SET gold = gold + ? WHERE id = ?", amount, to).await?;
+    let taken = change(&mut *tx, "UPDATE heroes SET gold = gold - ? WHERE id = ?", amount, from).await?;
+    if given + taken != 2 {
+        bail!("one of the two is a ghost");
     }
-    change(pool, "UPDATE heroes SET gold = gold - ? WHERE id = ?", amount, from).await?;
+    tx.commit().await?;
```

## Quiz

A `?` leaves the function before `tx.commit()`. What happens to the changes?

- [ ] they are saved
- [x] they are undone when `tx` is dropped
- [ ] the database is locked forever
- [ ] it doesn't compile

If you forget the `commit`, all changes are gone. But you never have only half of them.
