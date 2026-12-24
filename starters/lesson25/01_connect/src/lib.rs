mod vault;

use sqlx::{AssertSqlSafe, SqlitePool};

pub const TABLES: &str = "CREATE TABLE heroes (id INTEGER PRIMARY KEY, name TEXT NOT NULL, level INTEGER NOT NULL)";

pub async fn add_hero(pool: &SqlitePool, name: &str, level: i64) -> Result<(), sqlx::Error> {
    let sql = format!("INSERT INTO heroes (name, level) VALUES ('{name}', {level})");
    sqlx::query(AssertSqlSafe(sql)).execute(pool).await?;
    Ok(())
}

pub async fn count(pool: &SqlitePool) -> Result<i64, sqlx::Error> {
    todo!()
}
