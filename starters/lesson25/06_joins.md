---
skill: Joins | A `LEFT JOIN` keeps rows without a partner, as an `Option`.
uses: vault.rs
crates: sqlx tokio
---
# The Census

> The king wants to know who is in which guild, and which guild is the strongest. But one hero has no guild.

A `JOIN` connects two tables. With a `LEFT JOIN` you get all rows of the left table, also those without a partner in the right table. The missing value is `NULL`. In Rust this is an `Option`:

```rust
use sqlx::FromRow;
# use sqlx::sqlite::SqlitePoolOptions;

#[derive(Debug, FromRow)]
struct Port {
    port: String,
    ships: i64,
}

# #[tokio::main]
# async fn main() -> Result<(), sqlx::Error> {
# let pool = SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await?;
# sqlx::raw_sql("CREATE TABLE ports (id INTEGER PRIMARY KEY, name TEXT); CREATE TABLE ships (name TEXT, port_id INTEGER); INSERT INTO ports VALUES (1, 'Bay'); INSERT INTO ships VALUES ('Argo', 1), ('Tub', NULL)").execute(&pool).await?;
let all: Vec<(String, Option<String>)> =
    sqlx::query_as("SELECT s.name, p.name FROM ships s LEFT JOIN ports p ON p.id = s.port_id").fetch_all(&pool).await?;
let ports: Vec<Port> =
    sqlx::query_as("SELECT p.name AS port, COUNT(*) AS ships FROM ports p JOIN ships s ON s.port_id = p.id GROUP BY p.id")
        .fetch_all(&pool)
        .await?;
println!("{all:?} {ports:?}");
# Ok(())
# }
```

- For small questions, a tuple is fine. No struct needed.
- `AS` gives a column the name of your field.
- `GROUP BY` makes one row per group, for `COUNT` and `SUM`.

## Task

1. `roster` doesn't show that one hero has no guild. Use an `Option`.
2. `report`: for every guild with members its name, the number of members and the sum of their levels. The strongest first.

## Checks

```checks
#[tokio::test]
the_roster
    let roster = roster(&vault::open(TABLES).await).await.unwrap();
    roster.len() == 4
    format!("{:?}", roster[0]) == r#"("Ferris", Some("Iron Crabs"))"#
    format!("{:?}", roster[3]) == r#"("Wanderer", None)"#

#[tokio::test]
the_report
    let report = report(&vault::open(TABLES).await).await.unwrap();
    let row = |guild: &str, members, total_level| GuildReport { guild: guild.into(), members, total_level };
    report == [row("Moon Owls", 1, 30), row("Iron Crabs", 2, 19)]
```

## Hints

- `Result<Vec<(String, Option<String>)>, sqlx::Error>`. That's all for the first one.
- `SELECT g.name AS guild, COUNT(*) AS members, SUM(h.level) AS total_level FROM guilds g JOIN heroes h ON h.guild_id = g.id`
- And then `GROUP BY g.id ORDER BY total_level DESC`

## Solution

```diff src/lib.rs
 pub struct GuildReport {
     pub guild: String,
     pub members: i64,
     pub total_level: i64,
 }

-pub async fn roster(pool: &SqlitePool) -> Result<Vec<(String, String)>, sqlx::Error> {
+pub async fn roster(pool: &SqlitePool) -> Result<Vec<(String, Option<String>)>, sqlx::Error> {
@@
 pub async fn report(pool: &SqlitePool) -> Result<Vec<GuildReport>, sqlx::Error> {
-    todo!()
+    let sql = "SELECT g.name AS guild, COUNT(*) AS members, SUM(h.level) AS total_level
+               FROM guilds g JOIN heroes h ON h.guild_id = g.id GROUP BY g.id ORDER BY total_level DESC";
+    sqlx::query_as(sql).fetch_all(pool).await
```

## Quiz

A column can be `NULL`. Which type do you use for it?

- [ ] `String`
- [x] `Option<String>`
- [ ] `Box<String>`
- [ ] `Result<String>`

With a `String`, you can't see the difference between "no guild" and a guild with an empty name.
