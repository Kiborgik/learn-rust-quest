use super::{Role, Style, bold, colored, cols, gold, good, page_width, plain, soft, visible};
use std::io::{self, Write};

pub fn heading(text: &str) {
    out!("{} {}", colored(Role::Line, "◆"), bold(gold(text)));
}

pub fn heading_with(text: &str, note: &str) {
    let gap = cols().saturating_sub(2 + visible(text) + visible(note)).max(2);
    out!("{} {text}{}{note}", colored(Role::Line, "◆"), " ".repeat(gap));
}

pub fn bar(current: u32, total: u32, width: usize) -> String {
    bar_with(current, total, width, good)
}

pub fn bar_with(current: u32, total: u32, width: usize, color: Style) -> String {
    let filled = if total == 0 { width } else { ((current as usize * width) / total as usize).min(width) };
    if plain() {
        return format!("[{}{}]", "#".repeat(filled), "-".repeat(width - filled));
    }
    format!("{}{}", color("█".repeat(filled)), soft("░".repeat(width - filled)))
}

pub fn flow(indent: usize, parts: &[String], gap: &str) {
    let margin = " ".repeat(indent);
    let mut line = String::new();
    for part in parts {
        if !line.is_empty() && indent + visible(&line) + visible(gap) + visible(part) > page_width() {
            out!("{margin}{line}");
            line.clear();
        }
        if !line.is_empty() {
            line += gap;
        }
        line += part;
    }
    out!("{margin}{line}");
}

pub fn flush() {
    let _ = io::stdout().flush();
}
