use clap::Parser;
use std::io::Write;

#[derive(Debug, Parser)]
struct Cli {
    count: u32,
}

fn run(cli: Cli, out: &mut impl Write) -> anyhow::Result<()> {
    for i in 1..=cli.count {
        println!("Potion {i}");
    }
    println!("Total: {}", cli.count);
    Ok(())
}

fn main() -> anyhow::Result<()> {
    run(Cli::parse(), &mut std::io::stdout().lock())
}
