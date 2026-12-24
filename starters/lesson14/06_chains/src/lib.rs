use std::error::Error as StdError;
use thiserror::Error;

#[derive(Debug, Error)]
#[error("potion {0} is empty")]
pub struct PotionError(pub String);

#[derive(Debug, Error)]
#[error("quest {name} failed")]
pub struct QuestFailed {
    pub name: String,
    pub cause: PotionError,
}

pub fn chain_messages(err: &(dyn StdError + 'static)) -> Vec<String> {
    todo!()
}
