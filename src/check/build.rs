use super::digest::{self, Note};
use super::process::Finished;
use super::{Verdict, has_tests, json, run, sources, tool};
use crate::files::{self, EDITION};
use crate::parallel::in_parallel;
use crate::world::{Quest, STAGE};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;
use std::{env, fs};

pub const BUILD_LIMIT: Duration = Duration::from_secs(900);
const MANIFEST: &str = "Cargo.toml";
const TRIAL: &str = "trial";
const DOC_MARKS: &[&str] = &["/// ```", "//! ```", "[doc = include_str!"];

pub struct Program {
    path: PathBuf,
    args: Vec<String>,
    folder: Option<PathBuf>,
}

pub struct Built {
    pub notes: Vec<Note>,
    pub programs: Vec<Program>,
}

pub type Outcome = Result<Built, Verdict>;

impl Program {
    pub fn command(&self) -> Command {
        let mut command = Command::new(&self.path);
        command.args(&self.args);
        if let Some(folder) = &self.folder {
            command.current_dir(folder).env("CARGO_MANIFEST_DIR", folder);
        }
        command
    }
}

pub fn build_all(quests: &[&Quest]) -> Vec<Outcome> {
    let mut groups: BTreeMap<(&str, bool), Vec<&Quest>> = BTreeMap::new();
    for quest in quests {
        let project = match quest.package {
            Some(_) if quest.is_staged() => STAGE,
            Some(_) => "",
            None => quest.crate_name(),
        };
        groups.entry((project, has_tests(quest))).or_default().push(quest);
    }
    let groups: Vec<Vec<&Quest>> = groups.into_values().collect();
    let build = |group: &Vec<&Quest>| match group[0].package {
        Some(_) => with_cargo(group),
        None => vec![with_rustc(group[0], &files::exercises().join(&group[0].open), "quest")],
    };
    let ids = groups.iter().flatten().map(|quest| &quest.id);
    let mut found: BTreeMap<&String, Outcome> = ids.zip(in_parallel(&groups, build).into_iter().flatten()).collect();
    quests.iter().map(|quest| found.remove(&quest.id).expect("every quest is in one group")).collect()
}

pub fn build_code(quest: &Quest, code: &str) -> Outcome {
    let source = files::build_folder().join(TRIAL).join(format!("{}.rs", quest.id));
    let written = source.parent().map_or(Ok(()), fs::create_dir_all).and_then(|()| fs::write(&source, code));
    match written {
        Ok(()) => with_rustc(quest, &source, TRIAL),
        Err(problem) => Err(wont_build(problem.to_string())),
    }
}

fn with_rustc(quest: &Quest, source: &Path, folder: &str) -> Outcome {
    let output = files::build_folder().join(folder).join(format!("{}{}", quest.id, env::consts::EXE_SUFFIX));
    let _ = output.parent().map(fs::create_dir_all);
    let mut command = tool("RUSTC", "rustc");
    command
        .current_dir(files::home())
        .args([&format!("--edition={EDITION}"), "--color=always", "-o"])
        .arg(&output)
        .arg(files::short(source));
    if has_tests(quest) {
        command.args(["--test", "-Adead_code"]);
    }
    if cfg!(all(test, target_env = "msvc")) {
        command.args(["-Clinker=rust-lld", "-Cstrip=symbols"]);
    }
    let finished = run(&mut command, BUILD_LIMIT)?;
    let program = Program { path: output, args: vec![], folder: None };
    if finished.success { Ok(built(quest, &finished.stderr, vec![program])) } else { Err(wont_build(finished.stderr)) }
}

fn with_cargo(quests: &[&Quest]) -> Vec<Outcome> {
    let mut command = tool("CARGO", "cargo");
    command
        .args(["build", "--keep-going", "--message-format=json-diagnostic-rendered-ansi", "--manifest-path"])
        .arg(files::exercises().join(MANIFEST));
    for name in quests.iter().map(|quest| quest.crate_name()).collect::<BTreeSet<_>>() {
        command.args(["--package", name]);
    }
    let stages: BTreeSet<String> = quests.iter().flat_map(|quest| quest.stage_names()).collect();
    match (stages.is_empty(), has_tests(quests[0])) {
        (false, _) => command.args(stages.iter().map(|stage| format!("--test={stage}"))),
        (true, true) => command.arg("--tests"),
        (true, false) => command.arg("--bins"),
    };
    match run(&mut command, BUILD_LIMIT) {
        Ok(finished) => quests.iter().map(|quest| from_messages(quest, &finished)).collect(),
        Err(verdict) => quests.iter().map(|_| Err(verdict.clone())).collect(),
    }
}

fn from_messages(quest: &Quest, finished: &Finished) -> Outcome {
    let folder = quest.package.as_deref().unwrap_or_default();
    let manifest = format!("{folder}/{MANIFEST}");
    let stages: Vec<String> = quest.stage_names().collect();
    let is_mine = |line: &&str| {
        let path = json::text(line, "manifest_path").unwrap_or_default().replace('\\', "/");
        let target = json::text(line, "name").unwrap_or_default();
        path.ends_with(&manifest) && (!target.starts_with(STAGE) || stages.contains(&target))
    };
    let folder = files::exercises().join(folder);
    let mut output = String::new();
    let mut paths = Vec::new();
    for line in finished.stdout.lines().filter(is_mine) {
        if let Some(message) = json::text(line, "rendered") {
            if !output.contains(&message) {
                output += &message;
            }
        } else if let Some(path) = json::text(line, "executable")
            && is_test(line) == has_tests(quest)
        {
            paths.push(PathBuf::from(path));
        }
    }
    if digest::notes(&output).iter().any(|note| note.error) {
        return Err(wont_build(output));
    }
    if paths.is_empty() {
        return Err(wont_build(finished.stderr.clone()));
    }
    paths.sort();
    let mut programs: Vec<Program> =
        paths.into_iter().map(|path| Program { path, args: vec![], folder: Some(folder.clone()) }).collect();
    if has_tests(quest) && sources(quest).iter().any(|code| DOC_MARKS.iter().any(|mark| code.contains(mark))) {
        programs.push(doc_tests(folder.join(MANIFEST)));
    }
    Ok(built(quest, &output, programs))
}

fn is_test(line: &str) -> bool {
    let profile = line.split_once("\"profile\":{").and_then(|(_, rest)| rest.split('}').next());
    profile.is_some_and(|profile| profile.contains("\"test\":true"))
}

fn doc_tests(manifest: PathBuf) -> Program {
    let args = ["test", "--doc", "--quiet", "--color=always", "--manifest-path", &manifest.display().to_string(), "--"];
    let path = tool("CARGO", "cargo").get_program().into();
    Program { path, args: args.map(String::from).to_vec(), folder: None }
}

fn wont_build(output: String) -> Verdict {
    Verdict::WontBuild { output }
}

fn built(quest: &Quest, output: &str, programs: Vec<Program>) -> Built {
    let notes = digest::notes(output).into_iter().filter(|note| is_yours(note, quest)).collect();
    Built { notes, programs }
}

fn is_yours(note: &Note, quest: &Quest) -> bool {
    let mentions = |file: &str| note.text.contains(file.rsplit('/').next().unwrap_or(file));
    if quest.is_staged() { mentions(&quest.open) } else { !quest.brief.settings.uses.iter().any(|file| mentions(file)) }
}
