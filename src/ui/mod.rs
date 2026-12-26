#[macro_use]
mod page;

mod canvas;
mod layout;
mod markdown;
mod motion;
mod signal;
mod skin;
mod sound;
mod style;
mod term;
mod text;

pub use canvas::Canvas;
pub use layout::*;
pub use markdown::{code_rows, highlight, in_rows, print_blocks, say, say_after};
pub use motion::*;
pub use page::*;
pub use signal::*;
pub use skin::{
    Ink, Rgb, Role, colored, ground, has_colors, has_smooth_light, hex_of, mix, skins, undress, wear, worn,
};
pub use sound::Tune;
pub use style::*;
pub use text::{code_note, cut, end_of, fit, fold, rows_of, visible};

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
        term::when_stopped(no_signal() + undress());
    }
}

pub fn leave() {
    signal(Signal::Clear);
    print!("{}", undress());
    flush();
}

pub fn plain() -> bool {
    *PLAIN.get().unwrap_or(&false)
}
