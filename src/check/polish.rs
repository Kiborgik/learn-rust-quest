use super::{Place, RUST, digest, json, process, tool};
use crate::ansi::strip;
use crate::diff::{self, Side};
use crate::files::{self, EDITION};
use crate::parallel::apart;
use crate::world::{Quest, World};
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

const LIMIT: Duration = Duration::from_secs(300);
const HUNK: &str = "Diff in ";
const HELP: &str = "help: ";
const MORE: &str = "for further information visit ";
const SHOWN: usize = 3;
const ALLOWED: &str = "-Adead_code";

type Tool = fn(&World, &Quest, &AtomicBool) -> Option<Vec<Tip>>;
const TOOLS: &[(&str, Tool)] = &[("rustfmt", rustfmt), ("clippy", clippy)];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tip {
    pub place: Place,
    pub text: String,
    pub better: Vec<String>,
    pub link: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Seal {
    pub tool: &'static str,
    pub tip: Option<Tip>,
}

pub struct Polish {
    news: Receiver<Seal>,
    stopped: Arc<AtomicBool>,
}

impl Polish {
    pub fn start(world: &'static World, quest: &'static Quest) -> Polish {
        let (sender, news) = mpsc::channel();
        let stopped = Arc::new(AtomicBool::new(false));
        for (name, tool) in TOOLS {
            let (sender, stopped) = (sender.clone(), stopped.clone());
            apart(move || {
                if let Some(tips) = tool(world, quest, &stopped) {
                    let _ = sender.send(Seal { tool: name, tip: tips.into_iter().next() });
                }
            });
        }
        Polish { news, stopped }
    }

    pub fn seals(&self, patience: Duration) -> Vec<Seal> {
        let end = Instant::now() + patience;
        let next = || self.news.recv_timeout(end.saturating_duration_since(Instant::now())).ok();
        std::iter::from_fn(next).collect()
    }
}

impl Drop for Polish {
    fn drop(&mut self) {
        self.stopped.store(true, Ordering::Relaxed);
    }
}

fn own_lines(world: &World, quest: &Quest) -> Vec<(String, Vec<usize>)> {
    let shipped = files::pieces(world, quest).unwrap_or_default();
    let own = |(path, text): (String, String)| {
        let piece = shipped.iter().find(|piece| piece.path == path);
        let old = piece.map(|piece| String::from_utf8_lossy(&piece.data).into_owned()).unwrap_or_default();
        let now = diff::lines(&old, files::own_code(&text)).into_iter().filter(|(side, _)| *side != Side::Old);
        let lines = now.zip(1..).filter(|((side, _), _)| *side == Side::New).map(|(_, line)| line).collect();
        (path, lines)
    };
    files::snapshot(quest).into_iter().filter(|(path, _)| path.ends_with(RUST)).map(own).collect()
}

fn is_own(place: &Place, own: &[(String, Vec<usize>)]) -> bool {
    own.iter().any(|(path, lines)| place.file.ends_with(path) && lines.contains(&place.line))
}

fn rustfmt(world: &World, quest: &Quest, stopped: &AtomicBool) -> Option<Vec<Tip>> {
    let own = own_lines(world, quest);
    let mut command = tool("RUSTFMT", "rustfmt");
    let paths = own.iter().map(|(path, _)| files::exercises().join(path));
    command.current_dir(files::home()).args(["--check", "--edition", EDITION]).args(paths);
    let finished = process::run(&mut command, LIMIT, stopped).ok()??;
    let output = strip(&finished.stdout);
    let tips: Vec<Tip> = output.split(HUNK).skip(1).filter_map(hunk).collect();
    if tips.is_empty() && !finished.success {
        return None;
    }
    Some(tips.into_iter().filter(|tip| is_own(&tip.place, &own)).collect())
}

fn hunk(text: &str) -> Option<Tip> {
    let (header, body) = text.split_once('\n')?;
    let (file, line) = header.trim_end().trim_end_matches(':').rsplit_once(':')?;
    let place = body.lines().position(|line| line.starts_with(['-', '+']))?;
    let new =
        body.lines().skip(place).skip_while(|line| line.starts_with('-')).map_while(|line| line.strip_prefix('+'));
    Some(Tip {
        place: Place { file: file.replace('\\', "/"), line: line.parse::<usize>().ok()? + place },
        text: "It writes this place like this:".into(),
        better: new.take(SHOWN).map(String::from).collect(),
        link: String::new(),
    })
}

fn clippy(world: &World, quest: &Quest, stopped: &AtomicBool) -> Option<Vec<Tip>> {
    let finished = process::run(&mut clippy_command(quest), LIMIT, stopped).ok()??;
    let messages = finished.stdout.lines().filter_map(|line| json::text(line, "rendered"));
    let output = if quest.package.is_some() { messages.collect() } else { finished.stderr };
    if !finished.success {
        return None;
    }
    let own = own_lines(world, quest);
    let tips =
        digest::notes(&output).into_iter().filter_map(|note| advice(&note.title(), note.place()?, &strip(&note.text)));
    Some(tips.filter(|tip| is_own(&tip.place, &own)).collect())
}

fn clippy_command(quest: &Quest) -> Command {
    if let Some(package) = &quest.package {
        let mut command = tool("CARGO", "cargo");
        let manifest = files::exercises().join(package).join("Cargo.toml");
        command.args(["clippy", "--no-deps", "--message-format=json-diagnostic-rendered-ansi", "--manifest-path"]);
        command.arg(manifest).args(super::has_tests(quest).then_some("--tests")).args(["--", ALLOWED]);
        return command;
    }
    let mut command = tool("CLIPPY_DRIVER", "clippy-driver");
    let folder = files::build_folder().join("polish");
    let _ = std::fs::create_dir_all(&folder);
    let output = folder.join(format!("{}.rmeta", quest.id));
    let source = files::short(&files::exercises().join(&quest.open));
    command.current_dir(files::home()).args([&format!("--edition={EDITION}"), "--emit=metadata", ALLOWED, "-o"]);
    command.arg(output).arg(source);
    command.args(super::has_tests(quest).then_some("--test"));
    command
}

fn advice(title: &str, place: Place, text: &str) -> Option<Tip> {
    let after = |start: &str| text.split(start).nth(1).and_then(|rest| rest.lines().next()).unwrap_or_default();
    let helps = text.split(HELP).skip(1).filter_map(|help| help.lines().next());
    let help = helps.map(str::trim).find(|help| !help.starts_with(MORE)).unwrap_or_default();
    let new = text
        .lines()
        .filter_map(|line| line.trim_start_matches(|c: char| c.is_ascii_digit()).trim_start().strip_prefix("+ "));
    Some(Tip {
        place: Place { file: place.file.replace('\\', "/"), ..place },
        text: if help.is_empty() { title.to_string() } else { format!("{title}: {help}") },
        better: new.take(SHOWN).map(String::from).collect(),
        link: after(MORE).trim().to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world;
    use std::fs;

    #[test]
    fn only_tidy_code_gets_both_seals() {
        files::empty_home();
        let world = world::small();
        files::sync(world).unwrap();
        let quest = world.quests().next().unwrap();
        let tips = |code: &str| -> Vec<Vec<Tip>> {
            fs::write(files::exercises().join(&quest.open), code).unwrap();
            TOOLS.iter().map(|(_, tool)| tool(world, quest, &AtomicBool::new(false)).unwrap()).collect()
        };
        assert!(tips("fn main() {\n    println!(\"hi\");\n}\n").iter().all(Vec::is_empty));
        let found = tips(
            "fn main() {\n    let a=1;\n    if a == 1 {\n        return;\n    }\n}\n\nmod tests {\n    fn  b() {}\n}\n",
        );
        assert_eq!((found[0].len(), found[0][0].place.line, found[0][0].better.len()), (1, 2, 1));
        assert!(found[1][0].place.line == 4 && found[1][0].link.contains("needless_return"), "{:?}", found[1]);
    }

    #[test]
    fn a_tip_is_never_about_code_that_came_with_the_quest() {
        files::empty_home();
        let world = world::small();
        files::sync(world).unwrap();
        let quest = world.region(1).unwrap().quests.iter().find(|quest| quest.id == "l1_03_mutability").unwrap();
        files::solve(quest).unwrap();
        assert_eq!(clippy(world, quest, &AtomicBool::new(false)), Some(vec![]));
    }

    #[test]
    fn a_stopped_tool_gives_no_seal() {
        files::empty_home();
        let world = world::small();
        files::sync(world).unwrap();
        assert!(clippy(world, world.quests().next().unwrap(), &AtomicBool::new(true)).is_none());
    }
}
