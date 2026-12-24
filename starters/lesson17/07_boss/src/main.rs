use anyhow::{Context, Result};
use std::io::Write;

fn run(args: &[&str], state: &str, out: &mut impl Write) -> Result<String> {
    todo!()
}

fn main() -> Result<()> {
    let path = "ledger.json";
    let state = std::fs::read_to_string(path).unwrap_or_default();
    let args: Vec<String> = std::env::args().collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let state = run(&args, &state, &mut std::io::stdout().lock())?;
    std::fs::write(path, state).context("saving ledger.json")
}
