# 25 · The Deep Vault

Cheat sheet for databases with `sqlx`. You write SQL, Rust checks the types.

```toml
[dependencies]
sqlx = { version = "0.9", features = ["runtime-tokio", "sqlite"] }
tokio = { version = "1", features = ["full"] }
```

```rust
use sqlx::FromRow;
use sqlx::sqlite::SqlitePoolOptions;

#[derive(Debug, FromRow)]
struct Hero {
    id: i64,
    name: String,
    guild: Option<String>,
}

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let pool = SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await?;
    sqlx::query("CREATE TABLE heroes (id INTEGER PRIMARY KEY, name TEXT NOT NULL, guild TEXT)").execute(&pool).await?;

    let mut tx = pool.begin().await?;
    sqlx::query("INSERT INTO heroes (name) VALUES (?)").bind("Ferris").execute(&mut *tx).await?;
    tx.commit().await?;

    let find = sqlx::query_as::<_, Hero>("SELECT id, name, guild FROM heroes WHERE name = ?");
    println!("{:?}", find.bind("Ferris").fetch_optional(&pool).await?);
    Ok(())
}
```

| You want | Use |
|---|---|
| to change something | `query(...).execute(&pool)`, then `rows_affected()` or `last_insert_rowid()` |
| one value | `query_scalar(...).fetch_one(&pool)` |
| rows as a type | `query_as::<_, T>(...)` and `#[derive(FromRow)]`, or a tuple |
| none or one | `.fetch_optional(&pool)` |
| all of them | `.fetch_all(&pool)` |
| all or nothing | `pool.begin()`, `&mut *tx`, `commit()` |
| new tables over time | `migrations/0001_name.sql` and `sqlx::migrate!()` |
| to know which rule was broken | `error.is_unique_violation()` and similar methods |

## Good to know

- **Never** write a value into the SQL text. Use `?` and `.bind()`. In Postgres it is `$1`.
- `NULL` is an `Option` in Rust.
- A `:memory:` database belongs to **one** connection. That's why the pool here has only one.
- `sqlx::query!` can check your SQL against a real database while you build. It needs a `DATABASE_URL` for that.

| Another crate | Style |
|---|---|
| `rusqlite` | small, SQLite only, no async |
| `diesel` | you write Rust, it writes the SQL |
| `sea-orm` | like an ORM, on top of `sqlx` |
