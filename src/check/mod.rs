mod digest;
mod hp;
mod process;
mod report;

pub use digest::{Failure, Note};
pub use hp::{Foe, Hp, hp};
pub use report::{Report, Verdict};

use crate::files::{self, EDITION, Piece};
use crate::lex;
use crate::world::{FightKind, Quest, World};
use process::Finished;
use report::{Tests, count_tests, same_text, tidy};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;
use std::{env, fs};

const FILE_LIMIT: Duration = Duration::from_secs(10);
const PACKAGE_LIMIT: Duration = Duration::from_secs(30);
const BUILD_LIMIT: Duration = Duration::from_secs(900);
const TEST_ARGS: &[&str] = &["--color=always", "--test-threads=1"];
const TEST_MODULE: &str = "mod tests {";
const RUST: &str = ".rs";
const PAGE: &str = ".md";
const PAGE_TEST: &str = "\n```rust";
const TEST_MARKS: &[&str] = &["#[test]", "#[tokio::test", "#[rstest]"];

pub fn check(world: &World, quest: &Quest) -> Report {
    let folder = &files::exercises();
    let mut report = match build(quest, folder) {
        Ok(notes) => Report { notes, ..play(quest, folder) },
        Err(verdict) => verdict.into(),
    };
    for failure in &mut report.failures {
        failure.test = heading_above(folder, &failure.test).unwrap_or(std::mem::take(&mut failure.test));
    }
    let own = sources(quest, folder);
    report.banned = banned(quest, &own);
    if report.passed() {
        report.missing = missing(&quest.brief.settings.must, &own, &shipped(world, quest));
        if !report.banned.is_empty() || !report.missing.is_empty() {
            report.verdict = Verdict::Forbidden;
        }
    }
    report
}

pub fn foe(quest: &Quest, starter: &[Piece]) -> Foe {
    let own_tests = quest.stage_names().next_back().map(|name| name + RUST);
    let brief = format!("{}{PAGE}", quest.stem);
    let pages = starter.iter().filter(|p| p.path.ends_with(PAGE) && p.path != brief);
    let mut tests: u32 = pages.map(|p| String::from_utf8_lossy(&p.data).matches(PAGE_TEST).count() as u32).sum();
    let mut code = Vec::new();
    for piece in starter.iter().filter(|p| p.path.ends_with(RUST)) {
        let text = String::from_utf8_lossy(&piece.data).into_owned();
        if own_tests.as_ref().is_none_or(|own| piece.path.ends_with(own)) {
            tests += TEST_MARKS.iter().map(|mark| lex::count(&text, mark)).sum::<u32>();
        }
        code.push(text);
    }
    let banned = banned(quest, &code).iter().map(|(_, count)| count).sum();
    let lines = quest.brief.expected_output().map_or(0, |text| text.lines().count() as u32);
    Foe { tests, lines, banned, strongest: 1 }
}

fn heading_above(folder: &Path, test: &str) -> Option<String> {
    let (page, rest) = test.split_once(" - ").filter(|(page, _)| page.ends_with(PAGE))?;
    let line: usize = rest.rsplit_once("(line ")?.1.trim_end_matches(')').parse().ok()?;
    let text = fs::read_to_string(folder.join(page)).ok()?;
    let heading = text.lines().take(line).filter(|l| l.starts_with('#')).last()?;
    Some(heading.trim_start_matches('#').trim().to_string())
}

fn tool(variable: &str, fallback: &str) -> Command {
    Command::new(env::var(variable).unwrap_or_else(|_| fallback.into()))
}

pub fn explain(code: &str) -> Option<String> {
    let finished = run(tool("RUSTC", "rustc").args(["--explain", code]), FILE_LIMIT).ok()?;
    finished.success.then_some(finished.stdout)
}

fn build(quest: &Quest, folder: &Path) -> Result<Vec<Note>, Verdict> {
    let mut command = match &quest.package {
        Some(package) => package_build(quest, &folder.join(package)),
        None => file_build(quest, &folder.join(&quest.open)),
    };
    let finished = run(&mut command, BUILD_LIMIT)?;
    if finished.success {
        Ok(digest::notes(&finished.stderr).into_iter().filter(|note| is_yours(note, quest)).collect())
    } else {
        Err(Verdict::WontBuild { output: finished.stderr })
    }
}

fn is_yours(note: &Note, quest: &Quest) -> bool {
    let mentions = |file: &str| note.text.contains(file.rsplit('/').next().unwrap_or(file));
    if quest.is_staged() { mentions(&quest.open) } else { !quest.brief.settings.uses.iter().any(|file| mentions(file)) }
}

fn run(command: &mut Command, limit: Duration) -> Result<Finished, Verdict> {
    match process::run(command, limit) {
        Ok(Some(finished)) => Ok(finished),
        Ok(None) => Err(Verdict::TooSlow { seconds: limit.as_secs() }),
        Err(e) => Err(Verdict::NoTool { problem: format!("{}: {e}", command.get_program().display()) }),
    }
}

fn has_tests(quest: &Quest) -> bool {
    quest.brief.expected_output().is_none()
}

fn binary(quest: &Quest) -> PathBuf {
    files::build_folder().join("quest").join(format!("{}{}", quest.id, env::consts::EXE_SUFFIX))
}

fn file_build(quest: &Quest, source: &Path) -> Command {
    let output = binary(quest);
    let _ = output.parent().map(fs::create_dir_all);
    let mut command = tool("RUSTC", "rustc");
    command
        .current_dir(files::home())
        .args([&format!("--edition={EDITION}"), "--color=always", "-o"])
        .arg(output)
        .arg(files::short(source));
    if has_tests(quest) {
        command.args(["--test", "-Adead_code"]);
    }
    command
}

fn cargo(quest: &Quest, package: &Path, action: &str) -> Command {
    let mut command = tool("CARGO", "cargo");
    command.args([action, "--quiet", "--color=always", "--manifest-path"]).arg(package.join("Cargo.toml"));
    for stage in quest.stage_names() {
        command.args(["--test", &stage]);
    }
    command
}

fn package_build(quest: &Quest, package: &Path) -> Command {
    if !has_tests(quest) {
        return cargo(quest, package, "build");
    }
    let mut command = cargo(quest, package, "test");
    command.arg("--no-run");
    command
}

fn play(quest: &Quest, folder: &Path) -> Report {
    let phases = match quest.fight().map(|f| f.kind) {
        Some(FightKind::Phases(count)) => count,
        _ => return judge(quest, play_command(quest, folder, None)),
    };
    let mut won = 0;
    for phase in 1..=phases {
        let mut report = judge(quest, play_command(quest, folder, Some(phase)));
        report.phase = phase;
        won += report.tests.map_or(0, |t| t.passed);
        if !report.passed() || phase == phases {
            report.tests = report.tests.map(|t| Tests { passed: won, ..t });
            return report;
        }
    }
    Verdict::Passed { output: String::new() }.into()
}

fn play_command(quest: &Quest, folder: &Path, phase: Option<u32>) -> Command {
    let mut command = match &quest.package {
        None => Command::new(binary(quest)),
        Some(package) if has_tests(quest) => {
            let mut command = cargo(quest, &folder.join(package), "test");
            command.args(["--no-fail-fast", "--"]);
            command
        }
        Some(package) => cargo(quest, &folder.join(package), "run"),
    };
    if has_tests(quest) {
        command.args(phase.map(|n| format!("phase_{n}"))).args(TEST_ARGS);
    }
    command
}

fn judge(quest: &Quest, mut command: Command) -> Report {
    let limit = if quest.package.is_some() { PACKAGE_LIMIT } else { FILE_LIMIT };
    let finished = match run(&mut command, limit) {
        Ok(finished) => finished,
        Err(verdict) => return verdict.into(),
    };
    let everything = format!("{}{}", finished.stdout, finished.stderr);
    let tests = count_tests(&everything);
    let verdict = match quest.brief.expected_output() {
        Some(_) if !finished.success => Verdict::Crashed { output: everything },
        Some(expected) if !same_text(expected, &finished.stdout) => {
            Verdict::WrongOutput { expected: tidy(expected), got: tidy(&finished.stdout) }
        }
        None if !finished.success => Verdict::TestsFailed { output: everything },
        _ => Verdict::Passed { output: finished.stdout },
    };
    Report { tests, ..verdict.into() }
}

fn banned(quest: &Quest, sources: &[String]) -> Vec<(String, u32)> {
    let words = quest.brief.settings.ban.iter();
    words.map(|word| (word.clone(), count(sources, word))).filter(|(_, count)| *count > 0).collect()
}

fn missing(words: &[Vec<String>], own: &[String], shipped: &[String]) -> Vec<String> {
    let is_added = |word: &String| count(own, word) > count(shipped, word);
    words.iter().filter(|choice| !choice.iter().any(is_added)).map(|choice| choice[0].clone()).collect()
}

fn count(sources: &[String], word: &str) -> u32 {
    let own_code = |text: &String| lex::count(text.split(TEST_MODULE).next().unwrap_or(text), word);
    sources.iter().map(own_code).sum()
}

fn shipped(world: &World, quest: &Quest) -> Vec<String> {
    let is_code = |piece: &Piece| piece.path.ends_with(RUST) && (quest.package.is_some() || piece.path == quest.open);
    let mut pieces = files::pieces(world, quest).unwrap_or_default();
    pieces.retain(is_code);
    pieces.into_iter().map(|piece| String::from_utf8_lossy(&piece.data).into_owned()).collect()
}

fn sources(quest: &Quest, folder: &Path) -> Vec<String> {
    let paths = match &quest.package {
        Some(package) => {
            let files = files::files_under(&folder.join(package)).unwrap_or_default();
            files.into_iter().filter(|f| f.ends_with(RUST)).map(|f| format!("{package}/{f}")).collect()
        }
        None => vec![quest.open.clone()],
    };
    paths.iter().filter_map(|path| fs::read_to_string(folder.join(path)).ok()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{view, world};

    #[test]
    fn a_word_only_counts_if_the_player_adds_it() {
        let words = [vec!["match"], vec!["step_by", "rev"], vec!["loop"]];
        let words = words.map(|choice| choice.into_iter().map(String::from).collect::<Vec<_>>());
        let shipped = ["fn a() { match 1 {} }\nmod tests { fn b() { match 2 {} } }".to_string()];
        let own = ["fn a() { match 1 {} }\nfn b() { match 2 {} }\nfn c() { x.rev(); }".to_string()];
        assert_eq!(missing(&words, &shipped, &shipped), ["match", "step_by", "loop"]);
        assert_eq!(missing(&words, &own, &shipped), ["loop"]);
    }

    #[test]
    #[ignore = "builds every quest twice"]
    fn every_quest_starts_broken_and_can_be_won() {
        let _home = files::empty_home();
        let world = world::open().unwrap();
        files::sync(world).unwrap();
        let only: Option<u32> = env::var("REGION").ok().map(|region| region.parse().expect("a number"));
        let quests: Vec<&Quest> = world.quests().filter(|q| only.is_none_or(|region| q.region == region)).collect();
        assert!(!quests.is_empty(), "there is no region {only:?}");
        let mut problems = Vec::new();
        for quest in quests {
            let report = check(world, quest);
            match &report.verdict {
                Verdict::Passed { .. } => problems.push(format!("{} is solved as shipped", quest.id)),
                Verdict::NoTool { problem } => problems.push(format!("{}: {problem}", quest.id)),
                _ => {}
            }
            let unknown = report.codes().into_iter().filter(|code| world.beast(code).is_none());
            problems.extend(unknown.map(|code| format!("{}: no card for {code}", quest.id)));
            if let Err(problem) = files::solve(quest) {
                problems.push(format!("{}: {problem}", quest.id));
                continue;
            }
            let report = check(world, quest);
            if !report.passed() || !report.warnings().is_empty() {
                view::verdict(&report, 0);
                view::result(&report);
                problems.push(format!("{} is not won by its solution", quest.id));
            }
        }
        assert!(problems.is_empty(), "{}", problems.join("\n"));
    }

    #[test]
    #[ignore = "builds every example"]
    fn every_example_in_a_text_works() {
        let _home = files::empty_home();
        let world = world::open().unwrap();
        let briefs = world.quests().map(|quest| (quest.id.clone(), format!("{}{PAGE}", quest.stem)));
        let notes = world.regions().map(|region| (region.folder.clone(), region.notes()));
        let page = |(name, path): (String, String)| {
            format!("#[doc = include_str!({:?})]\npub mod {name} {{}}\n", files::starters().join(path))
        };
        let code: String = briefs.chain(notes).map(page).collect();
        let crates: Vec<&str> = world.crates.values().map(String::as_str).collect();
        let manifest = format!(
            "[package]\nname = \"examples\"\nedition = \"{EDITION}\"\n[workspace]\n[dependencies]\n{}\n",
            crates.join("\n")
        );
        let folder = files::exercises();
        fs::create_dir_all(folder.join("src")).unwrap();
        fs::write(folder.join("src/lib.rs"), code).unwrap();
        fs::write(folder.join("Cargo.toml"), manifest).unwrap();
        let mut command = tool("CARGO", "cargo");
        command.args(["test", "--doc", "--quiet", "--manifest-path"]).arg(folder.join("Cargo.toml"));
        let finished = process::run(&mut command, BUILD_LIMIT).unwrap().expect("in time");
        assert!(finished.success, "{}{}", finished.stdout, finished.stderr);
    }
}
