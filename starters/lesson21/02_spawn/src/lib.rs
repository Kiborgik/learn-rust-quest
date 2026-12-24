use std::time::Duration;
use tokio::time::sleep;

pub async fn scout(region: &str) -> String {
    sleep(Duration::from_secs(region.len() as u64)).await;
    format!("{region}: clear")
}

pub async fn scout_all(regions: Vec<String>) -> Vec<String> {
    let mut handles = Vec::new();
    for region in &regions {
        handles.push(tokio::spawn(async { scout(region).await }));
    }
    let mut reports = Vec::new();
    for h in handles {
        reports.push(h.await.unwrap());
    }
    reports
}
