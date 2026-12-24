mod vault;

use sqlx::SqlitePool;

pub const TABLES: &str = "CREATE TABLE heroes (id INTEGER PRIMARY KEY, name TEXT NOT NULL, level INTEGER NOT NULL)";

pub async fn create(pool: &SqlitePool, name: &str) -> Result<i64, sqlx::Error> {
    todo!()
}

pub async fn level_up(pool: &SqlitePool, id: i64) -> Result<bool, sqlx::Error> {
    let done = sqlx::query("UPDATE heroes SET level = level + 1").execute(pool).await?;
    Ok(done.rows_affected() > 0)
}

pub async fn retire(pool: &SqlitePool, id: i64) -> Result<bool, sqlx::Error> {
    todo!()
}
