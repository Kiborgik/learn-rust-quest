pub mod mock;

pub async fn fetch_motd(base: &str) -> Result<String, reqwest::Error> {
    let response = reqwest::get(format!("{base}/motd")).await?;
    let body = response.text();
    Ok(body)
}

pub async fn fetch_both(base: &str) -> Result<String, reqwest::Error> {
    todo!()
}
