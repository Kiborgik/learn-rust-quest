use clap::{Parser, ValueEnum};

#[derive(Clone, Debug, PartialEq)]
enum Class {
    Warrior,
    Mage,
    Rogue,
}

#[derive(Parser, Debug)]
struct Cli {
    #[arg(long)]
    class: Class,
    #[arg(long, default_value_t = 1)]
    level: u8,
}

fn main() {
    let cli = Cli::parse();
    println!("A level {} {:?}", cli.level, cli.class);
}
