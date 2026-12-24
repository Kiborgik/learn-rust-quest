use clap::Parser;
use guildboard::cli::{Cli, run};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    run(Cli::parse(), &mut std::io::stdout()).await
}
