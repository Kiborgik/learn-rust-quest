use crate::api::router;
use crate::store::Store;
use anyhow::{Context, Result};
use serde::Deserialize;
use tokio::net::TcpListener;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

#[derive(Debug, PartialEq, Deserialize)]
pub struct Config {
    pub addr: String,
    pub database: String,
}

impl Default for Config {
    fn default() -> Config {
        todo!()
    }
}

impl Config {
    pub fn from_toml(text: &str) -> Result<Config, toml::de::Error> {
        todo!()
    }
}

pub struct Running {
    pub url: String,
}

pub async fn start(config: &Config) -> Result<Running> {
    todo!()
}

impl Running {
    pub async fn stop(self) -> Result<()> {
        todo!()
    }
}
