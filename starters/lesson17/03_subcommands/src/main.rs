use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
struct Cli {
    #[arg(long, default_value = "Ferris")]
    hero: String,
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    Attack {
        target: String,
    },
    Rest {
        #[arg(long, default_value_t = 8)]
        hours: u32,
    },
    Status,
}

fn run(cli: &Cli) -> String {
    todo!()
}

fn main() {
    println!("{}", run(&Cli::parse()));
}
