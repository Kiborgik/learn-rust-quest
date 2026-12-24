use crate::domain::{NewQuest, Quest, Summary};
use serde::Deserialize;
use std::time::Duration;

#[derive(Debug, thiserror::Error)]
pub enum ClientError {
    #[error("{message} (HTTP {status})")]
    Api { status: u16, message: String },
    #[error("can't reach the board: {0}")]
    Http(#[from] reqwest::Error),
}

#[derive(Deserialize)]
struct ErrorBody {
    error: String,
}

async fn check(resp: reqwest::Response) -> Result<reqwest::Response, ClientError> {
    if resp.status().is_success() {
        return Ok(resp);
    }
    let status = resp.status().as_u16();
    let message = match resp.json::<ErrorBody>().await {
        Ok(body) => body.error,
        Err(_) => "unknown error".to_string(),
    };
    Err(ClientError::Api { status, message })
}

pub struct GuildClient {}

impl GuildClient {
    pub fn new(base: &str) -> GuildClient {
        todo!()
    }

    pub async fn list(&self, done: Option<bool>) -> Result<Vec<Quest>, ClientError> {
        todo!()
    }

    pub async fn add(&self, title: &str, reward: i64) -> Result<Quest, ClientError> {
        todo!()
    }

    pub async fn get(&self, id: i64) -> Result<Quest, ClientError> {
        todo!()
    }

    pub async fn finish(&self, id: i64) -> Result<Quest, ClientError> {
        todo!()
    }

    pub async fn summary(&self) -> Result<Summary, ClientError> {
        todo!()
    }
}
