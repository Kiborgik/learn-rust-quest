mod vault;

use sqlx::{FromRow, SqlitePool};

pub const TABLES: &str = "
    CREATE TABLE heroes (id INTEGER PRIMARY KEY, name TEXT NOT NULL, level INTEGER NOT NULL);
    INSERT INTO heroes (name, level) VALUES ('Ferris', 12), ('Corro', 3), ('Lumi', 30);
";

#[derive(Debug, PartialEq, FromRow)]
pub struct Hero {
    pub id: i64,
    pub name: String,
    pub level: i64,
}

pub async fn find(pool: &SqlitePool, id: i64) -> Result<Option<Hero>, sqlx::Error> {
    let hero =
        sqlx::query_as::<_, Hero>("SELECT id, name, level FROM heroes WHERE id = ?").bind(id).fetch_one(pool).await?;
    Ok(Some(hero))
}

pub async fn strong(pool: &SqlitePool, min_level: i64) -> Result<Vec<Hero>, sqlx::Error> {
    todo!()
}
