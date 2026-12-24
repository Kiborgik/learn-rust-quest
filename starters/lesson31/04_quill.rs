#[cfg(test)]
mod cellar;

use std::io::{self, Write};
use std::path::Path;

fn write_labels(mut out: impl Write, barrels: u32) -> io::Result<()> {
    for n in 1..=barrels {
        writeln!(out, "barrel {n}")?;
    }
    Ok(())
}

fn add_line(path: &Path, line: &str) -> io::Result<()> {
    std::fs::write(path, line)
}

fn main() -> io::Result<()> {
    write_labels(io::stdout(), 3)
}
