pub mod mock;

use reqwest::StatusCode;
use std::time::Duration;
use tokio::time::sleep;

pub fn impatient_client() -> reqwest::Client {
    todo!()
}

pub async fn fetch_with_retry(client: &reqwest::Client, url: &str, attempts: u32) -> Result<String, reqwest::Error> {
    todo!()
}
