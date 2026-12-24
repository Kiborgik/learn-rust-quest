use crate::client::GuildClient;
use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use std::io::Write;

#[derive(Parser, Debug)]
#[command(name = "guildboard", about = "The guild's quest board")]
pub struct Cli {
    #[arg(long, default_value = "http://127.0.0.1:3000")]
    pub url: String,
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand, Debug, PartialEq)]
pub enum Command {
    List {
        #[arg(long, conflicts_with = "open")]
        done: bool,
        #[arg(long)]
        open: bool,
    },
    Summary,
}

pub async fn run(cli: Cli, out: &mut impl Write) -> Result<()> {
    todo!()
}
