use crate::ui::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Check,
    Hint,
    Brief,
    Explain,
    Solution,
    Map,
    Help,
    Quit,
    Go,
    Skip,
    Echo,
    Beasts,
    Restore,
    Reset,
}

struct Command {
    action: Action,
    keys: &'static [&'static str],
    label: &'static str,
    short: &'static str,
    help: &'static str,
}

const fn command(
    action: Action,
    keys: &'static [&'static str],
    label: &'static str,
    short: &'static str,
    help: &'static str,
) -> Command {
    Command { action, keys, label, short, help }
}

const COMMANDS: &[Command] = &[
    command(Action::Check, &["", "c", "check"], "Enter", "check", "check your file (saving it does the same)"),
    command(Action::Hint, &["h", "hint"], "h", "hint", "show a hint, it costs nothing"),
    command(Action::Brief, &["b", "brief"], "b", "brief", "read the lesson and the task again"),
    command(Action::Explain, &["e", "why", "explain"], "e", "why", "what the last compiler error means, with examples"),
    command(
        Action::Solution,
        &["s", "solution"],
        "s",
        "solution",
        "our solution, after the last hint or after you win",
    ),
    command(Action::Map, &["m", "map"], "m", "map", "regions, trophies, milestones"),
    command(Action::Help, &["?", "help"], "?", "more", "this list"),
    command(Action::Quit, &["q", "quit", "exit"], "q", "quit", "save and quit"),
    command(Action::Go, &["go"], "go 3-2", "", "go to another quest: go 3-2, go 9, go traits"),
    command(Action::Skip, &["skip"], "skip", "", "leave this quest for now, play the next one"),
    command(Action::Echo, &["echo"], "echo", "", "answer old quiz questions again"),
    command(Action::Beasts, &["beasts"], "beasts", "", "the compiler errors that you have seen"),
    command(Action::Restore, &["restore"], "restore", "", "start this quest again with the original files"),
    command(Action::Reset, &["reset"], "reset", "", "delete your progress and restore every file"),
];

pub fn parse(line: &str) -> Option<(Action, String)> {
    let line = line.trim();
    let (word, rest) = line.split_once(' ').unwrap_or((line, ""));
    let word = word.to_lowercase();
    let command = COMMANDS.iter().find(|c| c.keys.contains(&word.as_str()))?;
    Some((command.action, rest.trim().to_string()))
}

pub fn print_commands() {
    for command in COMMANDS {
        println!("  {}  {}", bold(format!("{:<7}", command.label)), command.help);
    }
}

pub fn prompt(shown: impl Fn(Action) -> Option<String>) {
    rule();
    let part = |command: &Command| {
        let note = shown(command.action)?;
        let gap = if note.is_empty() { "" } else { " " };
        Some(format!("{} {}{gap}{}", bold(command.label), command.short, dim(note)))
    };
    let parts: Vec<String> = COMMANDS.iter().filter(|c| !c.short.is_empty()).filter_map(part).collect();
    flow(2, &parts, &dim(" · "));
    print!("  > ");
    flush();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_commands() {
        let action = |line: &str| parse(line).map(|(action, _)| action);
        assert_eq!(action(""), Some(Action::Check));
        assert_eq!(action("  H "), Some(Action::Hint));
        assert_eq!(action("exit"), Some(Action::Quit));
        assert_eq!(action("dance"), None);
        assert_eq!(parse("Go  3-2 "), Some((Action::Go, "3-2".to_string())));
    }

    #[test]
    fn every_key_has_one_command() {
        let mut keys: Vec<&str> = COMMANDS.iter().flat_map(|c| c.keys.iter().copied()).collect();
        let count = keys.len();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), count);
    }
}
