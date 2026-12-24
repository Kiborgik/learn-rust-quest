use clap::Parser;

#[derive(Debug)]
struct Cli {
    name: String,
    times: u32,
}

fn announce(cli: &Cli) -> String {
    vec![format!("Hear ye! {} has arrived!", cli.name); cli.times as usize].join("\n")
}

fn main() {
    let cli = Cli::parse();
    println!("{}", announce(&cli));
}
