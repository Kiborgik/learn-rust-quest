mod vault;

use sqlx::{FromRow, SqlitePool};

pub const TABLES: &str = "
    CREATE TABLE guilds (id INTEGER PRIMARY KEY, name TEXT NOT NULL);
    CREATE TABLE heroes (id INTEGER PRIMARY KEY, name TEXT NOT NULL, level INTEGER NOT NULL,
                         guild_id INTEGER REFERENCES guilds(id));
    INSERT INTO guilds (id, name) VALUES (1, 'Iron Crabs'), (2, 'Moon Owls'), (3, 'Empty Hall');
    INSERT INTO heroes (name, level, guild_id) VALUES
        ('Ferris', 12, 1), ('Corro', 7, 1), ('Lumi', 30, 2), ('Wanderer', 5, NULL);
";

#[derive(Debug, PartialEq, FromRow)]
pub struct GuildReport {
    pub guild: String,
    pub members: i64,
    pub total_level: i64,
}

pub async fn roster(pool: &SqlitePool) -> Result<Vec<(String, String)>, sqlx::Error> {
    sqlx::query_as("SELECT h.name, g.name FROM heroes h LEFT JOIN guilds g ON g.id = h.guild_id ORDER BY h.id")
        .fetch_all(pool)
        .await
}

pub async fn report(pool: &SqlitePool) -> Result<Vec<GuildReport>, sqlx::Error> {
    todo!()
}
