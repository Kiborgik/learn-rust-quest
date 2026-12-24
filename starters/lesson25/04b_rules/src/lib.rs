mod vault;

use sqlx::SqlitePool;

pub const TABLES: &str = "
    CREATE TABLE heroes (id INTEGER PRIMARY KEY, name TEXT NOT NULL UNIQUE);
    CREATE TABLE items (id INTEGER PRIMARY KEY, name TEXT NOT NULL, hero INTEGER NOT NULL REFERENCES heroes(id));
";

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("hero {0} already exists")]
    Duplicate(String),
    #[error("hero {0} not found")]
    NotFound(i64),
    #[error(transparent)]
    Db(#[from] sqlx::Error),
}

pub async fn add_hero(pool: &SqlitePool, name: &str) -> Result<i64, StoreError> {
    let done = sqlx::query("INSERT INTO heroes (name) VALUES (?)").bind(name).execute(pool).await?;
    Ok(done.last_insert_rowid())
}

pub async fn give_item(pool: &SqlitePool, hero: i64, item: &str) -> Result<(), StoreError> {
    sqlx::query("INSERT INTO items (name, hero) VALUES (?, ?)").bind(item).bind(hero).execute(pool).await?;
    Ok(())
}
