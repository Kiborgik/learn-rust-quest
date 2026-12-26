use super::plain;
use std::env;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

static FEVER: AtomicBool = AtomicBool::new(false);
static WEATHER: OnceLock<String> = OnceLock::new();

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Signal {
    Clear,
    Good,
    Bad,
    Busy,
}

pub fn set_fever(burns: bool) {
    FEVER.store(burns, Ordering::Relaxed);
}

pub fn set_weather(falls: &str) {
    if !cfg!(test) {
        let _ = WEATHER.set(falls.to_string());
    }
}

pub fn weather() -> &'static str {
    WEATHER.get().map_or("", String::as_str)
}

pub fn has_fever() -> bool {
    FEVER.load(Ordering::Relaxed)
}

fn has_taskbar() -> bool {
    static KNOWN: OnceLock<bool> = OnceLock::new();
    *KNOWN.get_or_init(|| {
        let is = |name: &str, wanted: &[&str]| env::var(name).is_ok_and(|value| wanted.contains(&value.as_str()));
        env::var_os("WT_SESSION").is_some() || is("ConEmuANSI", &["ON"]) || is("TERM_PROGRAM", &["WezTerm", "ghostty"])
    })
}

pub fn signal(kind: Signal) {
    if !plain() && has_taskbar() {
        print!("{}", taskbar(kind));
    }
}

fn taskbar(kind: Signal) -> String {
    let (state, part) = match kind {
        Signal::Clear => (0, 0),
        Signal::Good => (1, 100),
        Signal::Bad => (2, 100),
        Signal::Busy => (3, 0),
    };
    format!("\x1b]9;4;{state};{part}\x07")
}

pub fn no_signal() -> String {
    if has_taskbar() { taskbar(Signal::Clear) } else { String::new() }
}
