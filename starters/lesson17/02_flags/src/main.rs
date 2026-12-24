use clap::Parser;

#[derive(Parser, Debug)]
struct Cli {
    name: String,
    loud: bool,
    #[arg(long)]
    title: Option<String>,
    tags: Vec<String>,
}

fn banner(cli: &Cli) -> String {
    let mut line = match &cli.title {
        Some(t) => format!("{t} {}", cli.name),
        None => cli.name.clone(),
    };
    if !cli.tags.is_empty() {
        line.push_str(&format!(" [{}]", cli.tags.join(", ")));
    }
    if cli.loud { line.to_uppercase() + "!" } else { line }
}

fn main() {
    println!("{}", banner(&Cli::parse()));
}
