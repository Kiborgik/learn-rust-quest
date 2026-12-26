use super::Game;
use super::commands::Step;
use super::visit::Visit;
use crate::files;
use crate::ui::{gold, say, soft};
use crate::world::World;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::{env, thread};

const ENDINGS: &[&str] = if cfg!(windows) { &[".exe", ".cmd", ".bat"] } else { &[""] };

fn on_this_pc(program: &str) -> Option<PathBuf> {
    let folders = env::var_os("PATH")?;
    env::split_paths(&folders).find_map(|folder| {
        let mut names = ENDINGS.iter().map(|ending| folder.join(format!("{program}{ending}")));
        names.find(|path| path.is_file())
    })
}

fn wanted() -> Vec<String> {
    let in_vs_code = env::var("TERM_PROGRAM").is_ok_and(|name| name == "vscode").then(|| "code".to_string());
    let chosen = ["VISUAL", "EDITOR"].iter().filter_map(|name| env::var(name).ok());
    let name = |path: String| Path::new(&path).file_stem().map(|stem| stem.to_string_lossy().into_owned());
    in_vs_code.into_iter().chain(chosen.filter_map(name)).collect()
}

fn editor(world: &World) -> Option<(PathBuf, &str)> {
    let wanted = wanted();
    let first = world.editors.iter().filter(|(program, _)| wanted.contains(program));
    let mut all = first.chain(&world.editors);
    all.find_map(|(program, args)| Some((on_this_pc(program)?, args.as_str())))
}

fn arguments(pattern: &str, file: &str, line: usize) -> Vec<String> {
    let fill = |word: &str| word.replace("{file}", file).replace("{line}", &line.to_string());
    pattern.split_whitespace().map(fill).collect()
}

impl Game {
    pub(super) fn open_editor(&mut self, visit: &mut Visit, _: &str) -> Step {
        let place = visit.report().and_then(|report| report.errors().first()?.place());
        let folder = files::exercises();
        let mut named = place.iter().flat_map(|place| [files::home().join(&place.file), folder.join(&place.file)]);
        let own = folder.join(&visit.quest.open);
        let path = named.find(|path| path.is_file()).unwrap_or(own);
        let line = place.map_or(1, |place| place.line);
        let shown = files::short(&path);
        let Some((program, pattern)) = editor(self.world) else {
            say(2, &format!("I don't know an editor on this PC. Your file is `{shown}`, line {line}."), gold);
            return Step::Wait;
        };
        let mut command = Command::new(program);
        command.args(arguments(pattern, &path.to_string_lossy(), line));
        match command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn() {
            Ok(mut child) => {
                thread::spawn(move || child.wait());
                say(2, &format!("`{shown}` opens at line {line}."), soft);
            }
            Err(problem) => say(2, &format!("The editor did not start: {problem}"), gold),
        }
        Step::Wait
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_with_spaces_stays_one_argument() {
        assert_eq!(arguments("--goto {file}:{line}", "my games/a.rs", 4), ["--goto", "my games/a.rs:4"]);
    }

    #[test]
    fn every_editor_gets_the_file() {
        let world = crate::world::open().unwrap();
        assert!(world.editors.len() > 5 && world.editors.iter().all(|(_, args)| args.contains("{file}")));
    }
}
