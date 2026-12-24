mod vault;
#[cfg(test)]
mod worm;

use sqlx::{FromRow, SqlitePool};

pub const TABLES: &str = "
    CREATE TABLE heroes (id INTEGER PRIMARY KEY, name TEXT NOT NULL UNIQUE,
                         gold INTEGER NOT NULL CHECK (gold >= 0));
    CREATE TABLE items (id INTEGER PRIMARY KEY, name TEXT NOT NULL, price INTEGER NOT NULL,
                        owner INTEGER NOT NULL REFERENCES heroes(id));
    CREATE TABLE trades (id INTEGER PRIMARY KEY, item INTEGER NOT NULL, buyer INTEGER NOT NULL);
";

#[derive(Debug, PartialEq, FromRow)]
pub struct Wealth {
    pub name: String,
    pub gold: i64,
    pub items: i64,
}

#[derive(Debug, thiserror::Error)]
pub enum VaultError {
    #[error("the name {0} is taken")]
    Duplicate(String),
    #[error("there is no item {0}")]
    NoItem(i64),
    #[error("not enough gold")]
    TooPoor,
    #[error(transparent)]
    Db(#[from] sqlx::Error),
}

pub async fn hire(pool: &SqlitePool, crew: &[(&str, i64)]) -> Result<(), VaultError> {
    for (name, gold) in crew {
        sqlx::query("INSERT INTO heroes (name, gold) VALUES (?, ?)").bind(name).bind(gold).execute(pool).await?;
    }
    Ok(())
}

pub async fn trade(pool: &SqlitePool, item: i64, buyer: i64) -> Result<(), VaultError> {
    let (price, seller): (i64, i64) =
        sqlx::query_as("SELECT price, owner FROM items WHERE id = ?").bind(item).fetch_one(pool).await?;
    let pay = "UPDATE heroes SET gold = gold + ? WHERE id = ?";
    sqlx::query(pay).bind(price).bind(seller).execute(pool).await?;
    sqlx::query("UPDATE items SET owner = ? WHERE id = ?").bind(buyer).bind(item).execute(pool).await?;
    sqlx::query(pay).bind(-price).bind(buyer).execute(pool).await?;
    sqlx::query("INSERT INTO trades (item, buyer) VALUES (?, ?)").bind(item).bind(buyer).execute(pool).await?;
    Ok(())
}

pub async fn wealth(pool: &SqlitePool) -> Result<Vec<Wealth>, VaultError> {
    todo!()
}
