use std::fmt::Display;

pub fn several<N: Display + PartialEq + From<u8>>(count: N, thing: &str) -> String {
    let many = match thing.strip_suffix('y') {
        _ if count == N::from(1) => return format!("{count} {thing}"),
        Some(start) if !start.ends_with(['a', 'e', 'o']) => format!("{start}ies"),
        _ if thing.ends_with("ch") || thing.ends_with("ss") => format!("{thing}es"),
        _ => format!("{thing}s"),
    };
    format!("{count} {many}")
}

pub const RIGHT_RESULT: &str = "✔ Right result!";

pub const FIRST_KEYS: &[(&str, &str)] =
    &[("h", "a hint, it costs nothing"), ("skin", "other colors"), ("?", "all commands"), ("q", "save and quit")];

pub const BETTER_ORDER: &str = "The quests have a better order now. Your progress and your files are safe.";

pub const START_AGAIN: &str = "You can start again with **reset**. Repeating helps you learn.";

pub const MAP_LEGEND: &str = "Follow the map from top to bottom. The numbers are only names. ✦ is a secret region.";

pub const STUCK: &str = "Stuck? Type **h** for a hint. It costs nothing.";
pub const TIRED: &str = "You have been at it for a long time. Type **rest** and sit down at the campfire.";

pub const STILL_HERE: &str = "The game goes on, too. `dungeon` has new rooms every day, `again` is a race with your old \
    tries, and `make` starts a quest of your own.";
pub const WHAT_NEXT: &str = "Now build something of your own with `cargo new`. Good next topics: procedural macros \
    (syn, quote), embedded Rust, WebAssembly, or games with bevy.";
