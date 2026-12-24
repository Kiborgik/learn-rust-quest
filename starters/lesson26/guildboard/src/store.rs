use crate::domain::{BoardError, NewQuest, Quest};
use sqlx::sqlite::SqlitePoolOptions;
use sqlx::{FromRow, SqlitePool};

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error(transparent)]
    Board(#[from] BoardError),
    #[error("database: {0}")]
    Db(#[from] sqlx::Error),
}

const SCHEMA: &str = include_str!("schema.sql");

#[derive(FromRow)]
struct QuestRow {
    id: i64,
    title: String,
    reward: i64,
    done: bool,
}

impl From<QuestRow> for Quest {
    fn from(r: QuestRow) -> Quest {
        Quest { id: r.id, title: r.title, reward: r.reward, done: r.done }
    }
}

#[derive(Clone)]
pub struct Store {
    pool: SqlitePool,
}

impl Store {
    pub async fn open(url: &str) -> Result<Store, AppError> {
        let pool =
            SqlitePoolOptions::new().max_connections(1).idle_timeout(None).max_lifetime(None).connect(url).await?;
        sqlx::query(SCHEMA).execute(&pool).await?;
        Ok(Store { pool })
    }

    pub async fn add(&self, new: NewQuest) -> Result<Quest, AppError> {
        todo!()
    }

    pub async fn get(&self, id: i64) -> Result<Quest, AppError> {
        todo!()
    }

    pub async fn list(&self, done: Option<bool>) -> Result<Vec<Quest>, AppError> {
        todo!()
    }

    pub async fn finish(&self, id: i64) -> Result<Quest, AppError> {
        todo!()
    }
}
