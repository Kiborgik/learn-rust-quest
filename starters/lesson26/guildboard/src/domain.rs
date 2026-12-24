use serde::{Deserialize, Serialize};

pub const MAX_REWARD: i64 = 1000;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Quest {
    pub id: i64,
    pub title: String,
    pub reward: i64,
    pub done: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NewQuest {
    pub title: String,
    pub reward: i64,
}

#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Summary {
    pub open: usize,
    pub done: usize,
    pub gold_paid: i64,
    pub gold_waiting: i64,
}

#[derive(Debug, PartialEq, thiserror::Error)]
pub enum BoardError {
    #[error("title can't be empty")]
    EmptyTitle,
    #[error("reward must be 1..={MAX_REWARD} gold, got {0}")]
    BadReward(i64),
    #[error("quest {0} not found")]
    NotFound(i64),
    #[error("quest {0} is already done")]
    AlreadyDone(i64),
}

impl NewQuest {
    pub fn validate(self) -> Result<NewQuest, BoardError> {
        todo!()
    }
}

impl Quest {
    pub fn finish(&mut self) -> Result<i64, BoardError> {
        todo!()
    }
}

impl Summary {
    pub fn of(quests: &[Quest]) -> Summary {
        todo!()
    }
}
