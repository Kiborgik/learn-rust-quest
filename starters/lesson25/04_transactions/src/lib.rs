mod vault;

use anyhow::{Result, bail};
use sqlx::SqlitePool;
use vault::change;

pub const TABLES: &str = "
    CREATE TABLE heroes (id INTEGER PRIMARY KEY, name TEXT NOT NULL, gold INTEGER NOT NULL CHECK (gold >= 0));
    INSERT INTO heroes (name, gold) VALUES ('Ferris', 100), ('Lumi', 20);
";

pub async fn transfer(pool: &SqlitePool, from: i64, to: i64, amount: i64) -> Result<()> {
    if change(pool, "UPDATE heroes SET gold = gold + ? WHERE id = ?", amount, to).await? == 0 {
        bail!("no hero {to}");
    }
    change(pool, "UPDATE heroes SET gold = gold - ? WHERE id = ?", amount, from).await?;
    Ok(())
}
