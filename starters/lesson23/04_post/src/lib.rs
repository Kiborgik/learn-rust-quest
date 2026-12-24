pub mod mock;

use serde::{Deserialize, Serialize};

#[derive(Serialize)]
pub struct NewHero {
    pub name: String,
    pub level: u32,
}

#[derive(Deserialize)]
struct Created {
    id: u32,
}

pub async fn register(client: &reqwest::Client, base: &str, hero: &NewHero) -> Result<u32, reqwest::Error> {
    todo!()
}
