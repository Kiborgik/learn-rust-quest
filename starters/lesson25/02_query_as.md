---
skill: Rows into structs | `FromRow` fills a struct from the columns with the same names.
uses: vault.rs
crates: sqlx tokio
---
# Rows into Structs

> The database gives you rows with numbers and texts. But you want a `Hero`.

`#[derive(FromRow)]` fills the fields from the columns with the same names. `query_as` returns values of your type:

```rust
use sqlx::FromRow;
# use sqlx::sqlite::SqlitePoolOptions;

#[derive(Debug, FromRow)]
struct Ship {
    name: String,
    crew: i64,
}

# #[tokio::main]
# async fn main() -> Result<(), sqlx::Error> {
# let pool = SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await?;
# sqlx::raw_sql("CREATE TABLE ships (name TEXT, crew INTEGER); INSERT INTO ships VALUES ('Argo', 50), ('Tub', 1)").execute(&pool).await?;
let big: Vec<Ship> = sqlx::query_as("SELECT name, crew FROM ships WHERE crew > ? ORDER BY name")
    .bind(10)
    .fetch_all(&pool)
    .await?;
let lost: Option<Ship> = sqlx::query_as("SELECT name, crew FROM ships WHERE name = ?")
    .bind("Atlantis")
    .fetch_optional(&pool)
    .await?;
println!("{big:?} {lost:?}");
# Ok(())
# }
```

Say how many rows you expect:

| Call | You get | No row? |
|---|---|---|
| `fetch_all` | `Vec<T>` | an empty one |
| `fetch_optional` | `Option<T>` | `None` |
| `fetch_one` | `T` | an error |

## Task

1. `find` fails if the hero doesn't exist. It should return `None`.
2. `strong` returns all heroes with at least `min_level`, the highest first.

## Checks

```checks
#[tokio::test]
finding
    let pool = vault::open(TABLES).await;
    find(&pool, 1).await.unwrap() == Some(Hero { id: 1, name: "Ferris".into(), level: 12 })
    find(&pool, 99).await.unwrap() == None

#[tokio::test]
the_strong_ones
    let pool = vault::open(TABLES).await;
    let names: Vec<String> = strong(&pool, 10).await.unwrap().into_iter().map(|hero| hero.name).collect();
    names == ["Lumi", "Ferris"]
    strong(&pool, 100).await.unwrap().is_empty()
```

## Hints

- `fetch_optional` already gives you what `find` has to return.
- `"SELECT id, name, level FROM heroes WHERE level >= ? ORDER BY level DESC"`
- `sqlx::query_as(...).bind(min_level).fetch_all(pool).await`

## Solution

```diff src/lib.rs
 pub async fn find(pool: &SqlitePool, id: i64) -> Result<Option<Hero>, sqlx::Error> {
-    let hero =
-        sqlx::query_as::<_, Hero>("SELECT id, name, level FROM heroes WHERE id = ?").bind(id).fetch_one(pool).await?;
-    Ok(Some(hero))
+    sqlx::query_as("SELECT id, name, level FROM heroes WHERE id = ?").bind(id).fetch_optional(pool).await
@@
 pub async fn strong(pool: &SqlitePool, min_level: i64) -> Result<Vec<Hero>, sqlx::Error> {
-    todo!()
+    let sql = "SELECT id, name, level FROM heroes WHERE level >= ? ORDER BY level DESC";
+    sqlx::query_as(sql).bind(min_level).fetch_all(pool).await
```

## Quiz

A query finds one row or no row. Which call do you use?

- [ ] `fetch_one`
- [ ] `fetch_all`
- [x] `fetch_optional`
- [ ] `execute`

It returns an `Option`. So the caller has to think about the case without a hero.
