use super::{Style, dim, green, plain, term};
use std::io::{self, Write};

pub fn cols() -> usize {
    term::width().or_else(|| std::env::var("COLUMNS").ok()?.parse().ok()).unwrap_or(72).clamp(40, 72)
}

pub fn rule() {
    if plain() {
        println!();
    } else {
        println!("{}", dim("─".repeat(cols())));
    }
}

pub fn bar(current: u32, total: u32, width: usize) -> String {
    bar_with(current, total, width, green)
}

pub fn bar_with(current: u32, total: u32, width: usize, color: Style) -> String {
    let filled = if total == 0 { width } else { ((current as usize * width) / total as usize).min(width) };
    if plain() {
        return format!("[{}{}]", "#".repeat(filled), "-".repeat(width - filled));
    }
    format!("{}{}", color("█".repeat(filled)), dim("░".repeat(width - filled)))
}

pub fn flow(indent: usize, parts: &[String], gap: &str) {
    let width = |text: &str| crate::ansi::strip(text).chars().count();
    let margin = " ".repeat(indent);
    let mut line = String::new();
    for part in parts {
        if !line.is_empty() && indent + width(&line) + width(gap) + width(part) > cols() {
            println!("{margin}{line}");
            line.clear();
        }
        if !line.is_empty() {
            line += gap;
        }
        line += part;
    }
    println!("{margin}{line}");
}

pub fn clear() {
    if plain() {
        println!("\n");
        return;
    }
    print!("\x1b[2J\x1b[H");
    flush();
}

pub fn flush() {
    let _ = io::stdout().flush();
}
