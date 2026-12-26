---
skill: Everything can fail | Put changes that belong together into one transaction.
uses: vault.rs worm.rs
crates: sqlx thiserror tokio
fight: score 9 pages
---
# The Great Bookworm

> A worm lives in the database. It bites when you write something, and then your query fails.

```art
         ___________________________________
        |  . . . . . . . . . . . . . . . .  |
        |  . . .   ______   . . . .  __  .  |
        |  . .   /        \   . . . (  ) .  |
        |  .    |  o    o  |   . .   ''  .  |
        |  .    |    __    |   . . . . . .  |
        |  . .   \  (vv)  /   . .  ____  .  |
        |  . . .  )      (   . .  (    ) .  |
        |  . .   (        )   . .  '--'  .  |
        |   __    \        \____________    |
        |  (  )  . \                    \ . |
        |   ''  . . '------------.       |  |
        |  . . . . . . . . . . .  \_____/ . |
        |___________________________________|
```

Every change in a database can fail, for example if the disk is full. The worm stops the first change of a trade, then the second one, and so on. After each bite, the test checks the data. Every wrong line is one HP.

The code works as long as there is no error.

## Task

- `hire` adds all heroes of a crew, or none. If a name is taken, return `Duplicate`.
- `trade` gives the item to the buyer and the gold to the seller, and adds a row to `trades`. It does all of this, or nothing. Errors: `NoItem` and `TooPoor`.
- `wealth` returns **every** hero with their gold and the number of their items, the richest first.

Careful: this pool has only one connection. An open transaction uses it. If you use the `pool` at the same time, the query waits forever.

## Checks

```checks
async fn market() -> SqlitePool {
    let pool = vault::open(TABLES).await;
    hire(&pool, &[("Corro", 0), ("Ferris", 100), ("Lumi", 40)]).await.unwrap();
    let goods = "INSERT INTO items (name, price, owner) VALUES ('crown', 30, 2), ('boat', 90, 2)";
    sqlx::query(goods).execute(&pool).await.unwrap();
    pool
}

fn row(name: &str, gold: i64, items: i64) -> Wealth {
    Wealth { name: name.into(), gold, items }
}

#[tokio::test]
the_fight
    HP: worm::eaten_pages().await

#[tokio::test]
all_heroes_the_richest_first
    let pool = market().await;
    wealth(&pool).await.unwrap() == [row("Ferris", 100, 2), row("Lumi", 40, 0), row("Corro", 0, 0)]
    trade(&pool, 1, 3).await.unwrap();
    wealth(&pool).await.unwrap() == [row("Ferris", 130, 1), row("Lumi", 10, 1), row("Corro", 0, 0)]

#[tokio::test]
clear_errors
    let pool = market().await;
    matches!(trade(&pool, 2, 3).await, Err(VaultError::TooPoor))
    matches!(trade(&pool, 9, 3).await, Err(VaultError::NoItem(9)))
    matches!(hire(&pool, &[("Ada", 5), ("Lumi", 1)]).await, Err(VaultError::Duplicate(name)) if name == "Lumi")
    wealth(&pool).await.unwrap() == [row("Ferris", 100, 2), row("Lumi", 40, 0), row("Corro", 0, 0)]
```

## Hints

- `let mut tx = pool.begin().await?;`, then **every** query with `&mut *tx`, also the `SELECT`. At the end `tx.commit().await?`.
- `.fetch_optional(&mut *tx).await?.ok_or(VaultError::NoItem(item))?`
- A buyer below 0 breaks the `CHECK`: `Err(sqlx::Error::Database(error)) if error.is_check_violation() => return Err(VaultError::TooPoor)`
- `SELECT h.name, h.gold, COUNT(i.id) AS items FROM heroes h LEFT JOIN items i ON i.owner = h.id GROUP BY h.id ORDER BY h.gold DESC`

## Solution

```diff src/lib.rs
 pub async fn hire(pool: &SqlitePool, crew: &[(&str, i64)]) -> Result<(), VaultError> {
+    let mut tx = pool.begin().await?;
     for (name, gold) in crew {
-        sqlx::query("INSERT INTO heroes (name, gold) VALUES (?, ?)").bind(name).bind(gold).execute(pool).await?;
+        let insert = sqlx::query("INSERT INTO heroes (name, gold) VALUES (?, ?)").bind(name).bind(gold);
+        match insert.execute(&mut *tx).await {
+            Err(sqlx::Error::Database(error)) if error.is_unique_violation() => {
+                return Err(VaultError::Duplicate(name.to_string()));
+            }
+            result => result?,
+        };
     }
+    tx.commit().await?;
@@
 pub async fn trade(pool: &SqlitePool, item: i64, buyer: i64) -> Result<(), VaultError> {
-    let (price, seller): (i64, i64) =
-        sqlx::query_as("SELECT price, owner FROM items WHERE id = ?").bind(item).fetch_one(pool).await?;
+    let mut tx = pool.begin().await?;
+    let ask = sqlx::query_as("SELECT price, owner FROM items WHERE id = ?").bind(item);
+    let (price, seller): (i64, i64) = ask.fetch_optional(&mut *tx).await?.ok_or(VaultError::NoItem(item))?;
     let pay = "UPDATE heroes SET gold = gold + ? WHERE id = ?";
-    sqlx::query(pay).bind(price).bind(seller).execute(pool).await?;
-    sqlx::query("UPDATE items SET owner = ? WHERE id = ?").bind(buyer).bind(item).execute(pool).await?;
-    sqlx::query(pay).bind(-price).bind(buyer).execute(pool).await?;
-    sqlx::query("INSERT INTO trades (item, buyer) VALUES (?, ?)").bind(item).bind(buyer).execute(pool).await?;
+    sqlx::query(pay).bind(price).bind(seller).execute(&mut *tx).await?;
+    sqlx::query("UPDATE items SET owner = ? WHERE id = ?").bind(buyer).bind(item).execute(&mut *tx).await?;
+    match sqlx::query(pay).bind(-price).bind(buyer).execute(&mut *tx).await {
+        Err(sqlx::Error::Database(error)) if error.is_check_violation() => return Err(VaultError::TooPoor),
+        result => result?,
+    };
+    sqlx::query("INSERT INTO trades (item, buyer) VALUES (?, ?)").bind(item).bind(buyer).execute(&mut *tx).await?;
+    tx.commit().await?;
@@
 pub async fn wealth(pool: &SqlitePool) -> Result<Vec<Wealth>, VaultError> {
-    todo!()
+    let sql = "SELECT h.name, h.gold, COUNT(i.id) AS items FROM heroes h LEFT JOIN items i ON i.owner = h.id
+               GROUP BY h.id ORDER BY h.gold DESC";
+    Ok(sqlx::query_as(sql).fetch_all(pool).await?)
```

## Quiz

The power goes out in the middle of a transaction. What do you find in the database the next morning?

- [ ] the first half of the changes
- [x] everything as it was before the transaction
- [ ] a broken file
- [ ] all changes, they were already sent

Without a `commit`, the database undoes all changes. Banks use databases for this reason.
