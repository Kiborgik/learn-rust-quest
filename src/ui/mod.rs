mod effects;
mod layout;
mod markdown;
mod style;
mod term;

pub use effects::*;
pub use layout::*;
pub use markdown::{print_blocks, say, say_after};
pub use style::*;

use std::io::{self, IsTerminal};
use std::sync::OnceLock;

static PLAIN: OnceLock<bool> = OnceLock::new();

pub fn init(forced: bool) {
    let set = |name: &str| std::env::var_os(name).is_some_and(|v| !v.is_empty() && v != "0");
    let plain = forced
        || set("NO_COLOR")
        || std::env::var("TERM").is_ok_and(|t| t == "dumb")
        || (!io::stdout().is_terminal() && !set("CLICOLOR_FORCE"));
    let _ = PLAIN.set(plain);
    if !plain {
        term::enable_ansi();
    }
}

pub fn plain() -> bool {
    *PLAIN.get().unwrap_or(&false)
}
