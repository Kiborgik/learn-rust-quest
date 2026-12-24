use anyhow::Context;
use guildboard::server::{Config, start};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = match std::env::args().nth(1) {
        Some(path) => {
            let text = std::fs::read_to_string(&path).with_context(|| format!("reading {path}"))?;
            Config::from_toml(&text).with_context(|| format!("parsing {path}"))?
        }
        None => Config::default(),
    };
    let running = start(&config).await?;
    println!("The quest board is open at {} (Ctrl+C closes it)", running.url);
    tokio::signal::ctrl_c().await?;
    running.stop().await?;
    println!("Good night.");
    Ok(())
}
