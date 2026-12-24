use sqlx::sqlite::SqlitePoolOptions;
use sqlx::{Encode, Sqlite, SqliteExecutor, SqlitePool, Type};
use std::time::Duration;

pub async fn open(tables: &'static str) -> SqlitePool {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .idle_timeout(None)
        .max_lifetime(None)
        .acquire_timeout(Duration::from_secs(3))
        .connect("sqlite::memory:")
        .await
        .expect("a database in memory");
    sqlx::raw_sql(tables).execute(&pool).await.expect("valid SQL");
    pool
}

pub async fn change<'q, A, B>(
    db: impl SqliteExecutor<'_>,
    sql: &'static str,
    first: A,
    second: B,
) -> Result<u64, sqlx::Error>
where
    A: Encode<'q, Sqlite> + Type<Sqlite> + 'q,
    B: Encode<'q, Sqlite> + Type<Sqlite> + 'q,
{
    Ok(sqlx::query(sql).bind(first).bind(second).execute(db).await?.rows_affected())
}
