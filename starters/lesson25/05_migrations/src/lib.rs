mod vault;

use sqlx::SqlitePool;

pub async fn setup(pool: &SqlitePool) -> Result<(), sqlx::migrate::MigrateError> {
    todo!()
}

pub async fn add_hero(pool: &SqlitePool, name: &str) -> Result<i64, sqlx::Error> {
    let done = sqlx::query("INSERT INTO heroes (name) VALUES (?)").bind(name).execute(pool).await?;
    Ok(done.last_insert_rowid())
}

pub async fn add_item(pool: &SqlitePool, hero_id: i64, name: &str) -> Result<(), sqlx::Error> {
    vault::change(pool, "INSERT INTO items (hero_id, name) VALUES (?, ?)", hero_id, name).await?;
    Ok(())
}

pub async fn inventory(pool: &SqlitePool, hero_id: i64) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_scalar("SELECT name FROM items WHERE hero_id = ? ORDER BY id").bind(hero_id).fetch_all(pool).await
}
