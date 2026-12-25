use std::fmt::Display;

pub fn several<N: Display + PartialEq + From<u8>>(count: N, thing: &str) -> String {
    let end = if count == N::from(1) { "" } else { "s" };
    format!("{count} {thing}{end}")
}

pub const WONT_BUILD: &[&str] = &[
    "The compiler blocks your path!",
    "The compiler raises its shield.",
    "Not yet. The compiler found something.",
    "The compiler says no. It also says why.",
    "A wild compile error appears!",
];

pub const WRONG_OUTPUT: &[&str] =
    &["It runs! But the output is different.", "Almost. Compare the lines.", "Very close. Check every character."];

pub const TESTS_FAILED: &[&str] = &[
    "It builds! But a test fails.",
    "Almost. The tests want something else.",
    "It runs, but it isn't right yet.",
    "Your code runs, but the quest isn't done.",
];

pub const CRASHED: &[&str] = &["It builds, but then it panics.", "Boom! It crashed."];

pub const FORBIDDEN: &[&str] =
    &["It works! But one rule is still broken.", "The result is right, but you used something forbidden."];

pub const RIGHT_RESULT: &str = "✔ Right result!";

pub const WON: &[&str] = &[
    "★ QUEST COMPLETE ★",
    "★ WELL DONE ★",
    "★ THE CRAB IS HAPPY ★",
    "★ CLEAN BUILD, CLEAN WIN ★",
    "★ THE COMPILER SAYS YES ★",
    "★ ONE MORE BUG FIXED ★",
    "★ ZERO ERRORS ★",
];

pub const WELCOME: &str = "Rust Quest is a set of small Rust programs that don't work yet. \
    Read the lesson and the task, fix the file in your editor, and save it. The game checks it at once.";

pub const TIPS: &[&str] = &[
    "Every region ends with a boss, and every boss fight is different.",
    "Hints cost nothing. A win without a hint gives extra XP.",
    "Old quiz questions come back after some days, so that you don't forget the answers.",
];

pub const BETTER_ORDER: &str = "The quests have a better order now. Your progress and your files are safe.";

pub const START_AGAIN: &str = "You can start again with **reset**. Repeating helps you learn.";

pub const MAP_LEGEND: &str = "Follow the map from top to bottom. The numbers are only names. 🗝 is a secret region.";

pub const STUCK: &str = "Stuck? Type **h** for a hint. It costs nothing.";

pub const WHAT_NEXT: &str = "Now build something of your own with `cargo new`. Good next topics: procedural macros \
    (syn, quote), embedded Rust, WebAssembly, or games with bevy.";

pub const CRAB: &str = r"
        _~^~^~_
    \) /  o o  \ (/
      '_   -   _'
      / '-----' \";
