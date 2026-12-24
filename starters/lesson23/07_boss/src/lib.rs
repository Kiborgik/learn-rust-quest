mod mock;
mod towers;

use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Tower {
    pub name: String,
    pub roads: Vec<u32>,
}

pub async fn explore(base: &str) -> Result<Vec<String>, reqwest::Error> {
    let tower: Tower = reqwest::get(format!("{base}/towers/1")).await?.json().await?;
    Ok(vec![tower.name])
}
