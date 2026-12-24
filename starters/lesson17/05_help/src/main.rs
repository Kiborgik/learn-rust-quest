use clap::Parser;

#[derive(Debug, Parser)]
struct Cli {
    dice: String,
}

fn main() {
    let cli = Cli::parse();
    println!("Rolling {}", cli.dice);
}
