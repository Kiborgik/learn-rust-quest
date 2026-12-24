pub mod mock;

use serde::Deserialize;

#[derive(Debug, PartialEq)]
pub struct Hero {
    pub name: String,
    pub level: u32,
}

pub async fn hero(client: &reqwest::Client, base: &str) -> Result<Hero, reqwest::Error> {
    client.get(format!("{base}/hero")).send().await?.json().await
}

pub async fn party(client: &reqwest::Client, base: &str, min_level: u32) -> Result<Vec<String>, reqwest::Error> {
    todo!()
}
