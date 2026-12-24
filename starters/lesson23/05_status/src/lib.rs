pub mod mock;

use reqwest::StatusCode;
use serde::Deserialize;

#[derive(Debug, Deserialize, PartialEq)]
pub struct Hero {
    pub name: String,
    pub level: u32,
}

pub async fn scroll_text(client: &reqwest::Client, url: &str) -> Result<String, reqwest::Error> {
    client.get(url).send().await?.text().await
}

pub async fn find_hero(client: &reqwest::Client, base: &str, id: u32) -> Result<Option<Hero>, reqwest::Error> {
    todo!()
}
