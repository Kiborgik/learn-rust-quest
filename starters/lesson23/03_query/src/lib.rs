pub mod mock;

pub async fn search(
    client: &reqwest::Client,
    base: &str,
    token: &str,
    class: &str,
    min_level: u32,
) -> Result<String, reqwest::Error> {
    todo!()
}
