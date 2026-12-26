use super::visit::Visit;
use super::{Flow, Game};
use crate::ui::*;

pub enum Step {
    Check,
    Wait,
    Leave(Flow),
}

const ANSWER_WORDS: usize = 3;
const IN_OWN_QUESTS: [&str; 13] = ["", "h", "b", "e", "s", "o", "tries", "back", "restore", "skip", "make", "?", "q"];

type Run = fn(&mut Game, &mut Visit, &str) -> Step;
type Note = fn(&Game, &Visit) -> Option<String>;

pub struct Command {
    keys: &'static [&'static str],
    label: &'static str,
    short: &'static str,
    help: &'static str,
    note: Note,
    run: Run,
}

impl Command {
    fn works_for(&self, game: &Game) -> bool {
        !game.is_guest || IN_OWN_QUESTS.iter().any(|key| self.keys.contains(key))
    }
}

struct Group {
    title: &'static str,
    commands: &'static [Command],
}

const ALWAYS: Note = |_, _| Some(String::new());

const fn command(keys: &'static [&'static str], label: &'static str, help: &'static str, run: Run) -> Command {
    Command { keys, label, short: "", help, note: ALWAYS, run }
}

const fn short(short: &'static str, note: Note, command: Command) -> Command {
    Command { short, note, ..command }
}

const MENU: &[Group] = &[
    Group {
        title: "THIS QUEST",
        commands: &[
            short(
                "check",
                ALWAYS,
                command(&["", "c", "check"], "Enter", "check your file (saving it does the same)", |_, _, _| {
                    Step::Check
                }),
            ),
            short(
                "hint",
                Game::hints_left,
                command(&["h", "hint"], "h", "show a hint, it costs nothing", Game::show_hint),
            ),
            short(
                "lesson",
                ALWAYS,
                command(&["b", "brief", "lesson"], "b", "read the lesson and the task again", Game::show_lesson),
            ),
            short(
                "why",
                Game::has_code,
                command(
                    &["e", "why", "explain"],
                    "e",
                    "what the last compiler error means, with examples",
                    Game::show_why,
                ),
            ),
            short(
                "solution",
                Game::may_look,
                command(
                    &["s", "solution"],
                    "s",
                    "our solution, after the last hint or after you win",
                    Game::show_solution,
                ),
            ),
            short("editor", ALWAYS, command(&["o", "open"], "o", "open your file at the error", Game::open_editor)),
            command(&["tries"], "tries", "your tries here, as a film", Game::show_tries),
            command(
                &["again"],
                "again",
                "an old quest from the start, in a race with your ghost: again 1-3",
                Game::again,
            ),
            command(
                &["challenge"],
                "challenge",
                "a code of your tries, so that a friend can race against you",
                Game::challenge,
            ),
            command(&["plus"], "plus", "a cleared region again, but you start with empty files", Game::plus),
            command(&["back"], "back 2", "get the files of an older try again", Game::go_back),
            command(&["restore"], "restore", "start this quest again with the original files", Game::restore),
        ],
    },
    Group {
        title: "WHERE TO GO",
        commands: &[
            short("map", ALWAYS, command(&["m", "map"], "m", "the map, or another place: m 9", Game::show_map)),
            command(&["sky"], "sky", "a star for every skill, as bright as your memory", Game::show_sky),
            command(&["reef"], "reef", "your aquarium: it grows with everything that you win", Game::show_reef),
            command(&["parade"], "parade", "every monster that you beat walks by", Game::show_parade),
            command(&["trophies"], "trophies", "what you have won, and what is still open", Game::show_trophies),
            command(
                &["go"],
                "go 3-2",
                "go to another quest: go 3-2, go 9, go traits, or go with a code of a friend",
                Game::travel,
            ),
            short(
                "leave",
                |game, _| game.is_guest.then(String::new),
                command(&["skip"], "skip", "leave this quest for now, play the next one", |_, _, _| {
                    Step::Leave(Flow::Skip)
                }),
            ),
            command(&["five"], "five", "you only have five minutes: one question and one small quest", Game::five),
            command(&["dungeon"], "dungeon", "five rooms, three hearts, once a day", Game::dungeon),
            command(&["echo"], "echo", "answer old quiz questions again", Game::ask_echoes),
            command(&["book"], "book", "your skills, one from every quest: book, book 3, book vec", Game::show_spells),
            command(&["beasts"], "beasts", "the compiler errors that you have seen", Game::show_beasts),
            command(
                &["code"],
                "code",
                "how this game is made, a piece for every region: code, code 3",
                Game::show_code,
            ),
        ],
    },
    Group {
        title: "THE GAME",
        commands: &[
            command(&["me"], "me", "your crab: class, flame, hats and story", Game::show_me),
            command(&["name"], "name", "give your crab a name: name Olaf", Game::name_the_crab),
            command(&["hat"], "hat", "put on a hat: hat pirate, and without a name the usual one", Game::wear_a_hat),
            command(&["card"], "card", "a picture of your crab for your GitHub page", Game::make_a_card),
            command(&["make"], "make", "make your own quest, check it and send it to a friend", Game::make),
            command(&["play"], "play", "play an own quest: play bakery", Game::play_own),
            command(&["skin"], "skin", "other colors: skin amber", Game::choose_skin),
            command(&["rest"], "rest", "sit down at the campfire for 3 minutes", Game::rest),
            command(&["sound"], "sound", "8-bit sound, on or off", Game::turn_sound),
            command(&["reset"], "reset", "delete your progress and restore every file", Game::reset),
            short("more", ALWAYS, command(&["?", "help"], "?", "this list", Game::show_commands)),
            short(
                "quit",
                ALWAYS,
                command(&["q", "quit", "exit"], "q", "save and quit", |_, _, _| Step::Leave(Flow::Quit)),
            ),
        ],
    },
];

fn commands() -> impl Iterator<Item = &'static Command> {
    MENU.iter().flat_map(|group| group.commands)
}

pub fn parse(line: &str) -> Option<(&'static Command, String)> {
    let line = line.trim();
    let (word, rest) = line.split_once(' ').unwrap_or((line, ""));
    let word = word.to_lowercase();
    let command = commands().find(|command| command.keys.contains(&word.as_str()))?;
    Some((command, rest.trim().to_string()))
}

pub fn means(line: &str, key: &str) -> bool {
    parse(line).is_some_and(|(command, _)| command.keys.contains(&key))
}

pub fn print_commands(game: &Game) {
    let wide = commands().map(|command| command.label.len()).max().unwrap_or(0) + 1;
    for group in MENU {
        may_break();
        heading(group.title);
        for command in group.commands.iter().filter(|command| command.works_for(game)) {
            say_after(2, &format!("{:<wide$}", command.label), bold, command.help, as_is);
        }
        out!();
    }
}

impl Game {
    pub(super) fn obey(&mut self, visit: &mut Visit, line: &str) -> Step {
        if visit.asked.is_some() && line.split_whitespace().count() >= ANSWER_WORDS {
            return self.keep_answer(visit, line);
        }
        let Some((command, rest)) = parse(line) else {
            if self.hears_a_secret(line) {
                return Step::Wait;
            }
            say(2, &format!("I don't know `{}`. Type ? for the list of commands.", line.trim()), gold);
            return Step::Wait;
        };
        if !command.works_for(self) {
            say(2, "That belongs to your journey. `skip` takes you back to it.", gold);
            return Step::Wait;
        }
        (command.run)(self, visit, &rest)
    }

    pub(super) fn prompt(&self, visit: &Visit) {
        rule();
        let part = |command: &Command| {
            let note = (command.note)(self, visit)?;
            let gap = if note.is_empty() { "" } else { " " };
            Some(format!("{} {}{gap}{}", bold(command.label), command.short, soft(note)))
        };
        let parts: Vec<String> = commands()
            .filter(|command| !command.short.is_empty() && command.works_for(self))
            .filter_map(part)
            .collect();
        flow(2, &parts, &soft(" · "));
        put!("  > ");
        flush();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_commands() {
        assert!(means("", "check") && means("  H ", "hint") && means("exit", "q"));
        assert!(parse("dance").is_none());
        assert!(parse("Go  3-2 ").is_some_and(|(command, rest)| command.label == "go 3-2" && rest == "3-2"));
    }

    #[test]
    fn every_key_has_one_command() {
        let mut keys: Vec<&str> = commands().flat_map(|command| command.keys.iter().copied()).collect();
        let count = keys.len();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), count);
        assert!(IN_OWN_QUESTS.iter().all(|key| keys.contains(key)));
    }
}
