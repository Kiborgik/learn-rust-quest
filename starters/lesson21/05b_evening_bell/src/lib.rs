use tokio::sync::{mpsc, watch};

pub async fn post_office(mut letters: mpsc::Receiver<String>, mut bell: watch::Receiver<bool>) -> Vec<String> {
    let mut sent = Vec::new();
    while let Some(letter) = letters.recv().await {
        sent.push(letter);
    }
    sent
}
