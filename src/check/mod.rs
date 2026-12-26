mod build;
mod digest;
mod golden;
mod hp;
mod json;
mod polish;
mod process;
mod report;

pub use digest::{Failure, Note, Place};
pub use golden::{Golden, golden};
pub use hp::{Foe, Hp, hp, problems};
pub use polish::{Polish, Seal};
pub use report::{Report, Verdict};

use crate::files::{self, Piece};
use crate::lex;
use crate::parallel::in_parallel;
use crate::world::{FightKind, Quest, World};
use build::{Outcome, Program, build_all};
use process::Finished;
use report::{Tests, count_tests, rounds, same_text, tidy};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use std::{env, fs};

const FILE_LIMIT: Duration = Duration::from_secs(10);
const PACKAGE_LIMIT: Duration = Duration::from_secs(30);
const TEST_ARGS: &[&str] = &["--color=always", "--test-threads=1"];
const FAST_BUILDS: &[(&str, &str)] = &[
    ("CARGO_PROFILE_DEV_DEBUG", "0"),
    ("CARGO_PROFILE_DEV_STRIP", "symbols"),
    ("CARGO_INCREMENTAL", "0"),
    ("CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER", "rust-lld"),
];
const RUST: &str = ".rs";
const PAGE: &str = ".md";
const PAGE_TEST: &str = "\n```rust";
const TEST_MARKS: &[&str] = &["#[test]", "#[tokio::test", "#[rstest]"];

pub fn check(world: &World, quest: &Quest, runs: &AtomicBool) -> Report {
    let outcome = build_all(&[quest]).remove(0);
    runs.store(true, Ordering::Relaxed);
    examine(world, quest, &outcome)
}

pub fn trial(quest: &Quest, code: &str) -> Report {
    run_tests(quest, &build::build_code(quest, code))
}

fn run_tests(quest: &Quest, outcome: &Outcome) -> Report {
    match outcome {
        Ok(built) => Report { notes: built.notes.clone(), ..play(quest, &built.programs) },
        Err(verdict) => verdict.clone().into(),
    }
}

fn examine(world: &World, quest: &Quest, outcome: &Outcome) -> Report {
    let mut report = run_tests(quest, outcome);
    for failure in &mut report.failures {
        failure.test = heading_above(&failure.test).unwrap_or(std::mem::take(&mut failure.test));
    }
    let own = sources(quest);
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

fn heading_above(test: &str) -> Option<String> {
    let (page, rest) = test.split_once(" - ").filter(|(page, _)| page.ends_with(PAGE))?;
    let line: usize = rest.rsplit_once("(line ")?.1.trim_end_matches(')').parse().ok()?;
    let text = fs::read_to_string(files::exercises().join(page)).ok()?;
    let heading = text.lines().take(line).filter(|l| l.starts_with('#')).last()?;
    Some(heading.trim_start_matches('#').trim().to_string())
}

fn tool(variable: &str, fallback: &str) -> Command {
    let mut command = Command::new(env::var(variable).unwrap_or_else(|_| fallback.into()));
    if cfg!(test) {
        command.envs(FAST_BUILDS.iter().copied());
    }
    command
}

pub fn explain(code: &str) -> Option<String> {
    let finished = run(tool("RUSTC", "rustc").args(["--explain", code]), FILE_LIMIT).ok()?;
    finished.success.then_some(finished.stdout)
}

fn sources(quest: &Quest) -> Vec<String> {
    let folder = files::exercises();
    let paths = match &quest.package {
        Some(package) => {
            let files = files::files_under(&folder.join(package)).unwrap_or_default();
            files.into_iter().filter(|f| f.ends_with(RUST)).map(|f| format!("{package}/{f}")).collect()
        }
        None => vec![quest.open.clone()],
    };
    paths.iter().filter_map(|path| fs::read_to_string(folder.join(path)).ok()).collect()
}

fn run(command: &mut Command, limit: Duration) -> Result<Finished, Verdict> {
    match process::run(command, limit, &AtomicBool::new(false)) {
        Ok(Some(finished)) => Ok(finished),
        Ok(None) => Err(Verdict::TooSlow { seconds: limit.as_secs() }),
        Err(e) => Err(Verdict::NoTool { problem: format!("{}: {e}", command.get_program().display()) }),
    }
}

fn has_tests(quest: &Quest) -> bool {
    quest.brief.expected_output().is_none()
}

fn play(quest: &Quest, programs: &[Program]) -> Report {
    let phases = match quest.fight().map(|f| f.kind) {
        Some(FightKind::Phases(count)) => count,
        _ => return judge(quest, programs, None),
    };
    let mut won = 0;
    for phase in 1..=phases {
        let mut report = judge(quest, programs, Some(phase));
        report.phase = phase;
        won += report.tests.map_or(0, |t| t.passed);
        if !report.passed() || phase == phases {
            report.tests = report.tests.map(|t| Tests { passed: won, ..t });
            return report;
        }
    }
    Verdict::Passed { output: String::new() }.into()
}

pub fn limit(quest: &Quest) -> Duration {
    if quest.package.is_some() { PACKAGE_LIMIT } else { FILE_LIMIT }
}

fn judge(quest: &Quest, programs: &[Program], phase: Option<u32>) -> Report {
    let limit = limit(quest);
    let runs = in_parallel(programs, |program| {
        let mut command = program.command();
        if has_tests(quest) {
            command.args(phase.map(|n| format!("phase_{n}"))).args(TEST_ARGS);
        }
        run(&mut command, limit)
    });
    let (mut success, mut stdout, mut stderr) = (true, String::new(), String::new());
    for finished in runs {
        match finished {
            Ok(finished) => {
                success &= finished.success;
                stdout += &finished.stdout;
                stderr += &finished.stderr;
            }
            Err(verdict) => return verdict.into(),
        }
    }
    let everything = format!("{stdout}{stderr}");
    let (tests, rounds) = (count_tests(&everything), rounds(&everything));
    let verdict = match quest.brief.expected_output() {
        Some(_) if !success => Verdict::Crashed { output: digest::panics(&everything) },
        Some(expected) if !same_text(expected, &stdout) => {
            Verdict::WrongOutput { expected: tidy(expected), got: tidy(&stdout) }
        }
        None if !success => Verdict::TestsFailed { output: everything },
        _ => Verdict::Passed { output: stdout },
    };
    Report { tests, rounds, ..verdict.into() }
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
    sources.iter().map(|text| lex::count(files::own_code(text), word)).sum()
}

fn shipped(world: &World, quest: &Quest) -> Vec<String> {
    let is_code = |piece: &Piece| piece.path.ends_with(RUST) && (quest.package.is_some() || piece.path == quest.open);
    let mut pieces = files::pieces(world, quest).unwrap_or_default();
    pieces.retain(is_code);
    pieces.into_iter().map(|piece| String::from_utf8_lossy(&piece.data).into_owned()).collect()
}

#[cfg(test)]
mod tests {
    use super::build::BUILD_LIMIT;
    use super::*;
    use crate::files::EDITION;
    use crate::world::{Block, Region, blocks};
    use crate::{view, world};
    use std::collections::BTreeMap;
    use std::thread;

    fn check_all(world: &World, quests: &[&Quest]) -> Vec<Report> {
        let built: Vec<(&Quest, Outcome)> = quests.iter().copied().zip(build_all(quests)).collect();
        in_parallel(&built, |(quest, outcome)| examine(world, quest, outcome))
    }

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
        let only: Option<u32> = env::var("REGION").ok().map(|region| region.parse().expect("a number"));
        let world = world::part(|quest| only.is_none_or(|region| quest.region == region));
        let mut groups: BTreeMap<&str, Vec<&Quest>> = BTreeMap::new();
        for quest in world.quests() {
            let group = match quest.package {
                Some(_) if quest.is_staged() => quest.crate_name(),
                Some(_) => "packages",
                None => "files",
            };
            groups.entry(group).or_default().push(quest);
        }
        assert!(!groups.is_empty(), "there is no region {only:?}");
        let problems: Vec<String> = thread::scope(|scope| {
            let mut runs = Vec::new();
            for (name, quests) in &groups {
                let thread = thread::Builder::new().name(name.to_string());
                runs.push(thread.spawn_scoped(scope, || win_all(quests)).unwrap());
            }
            runs.into_iter().flat_map(|run| run.join().unwrap()).collect()
        });
        assert!(problems.is_empty(), "{}", problems.join("\n"));
    }

    fn win_all(quests: &[&Quest]) -> Vec<String> {
        files::empty_home();
        let world = world::part(|quest| quest.region == 1 || quests.iter().any(|wanted| wanted.id == quest.id));
        files::sync(world).unwrap();
        let stage = |quest: &Quest| quest.brief.settings.stage.unwrap_or(1);
        let last = quests.iter().map(|quest| stage(quest)).max().unwrap_or_default();
        let mut problems = Vec::new();
        for now in 1..=last + 1 {
            let wave: Vec<&Quest> =
                quests.iter().copied().filter(|quest| [now, now - 1].contains(&stage(quest))).collect();
            for (quest, report) in wave.iter().zip(check_all(world, &wave)) {
                if stage(quest) == now {
                    problems
                        .extend(broken_as_shipped(world, quest, &report).map(|what| format!("{}: {what}", quest.id)));
                } else if !report.passed() || !report.warnings().is_empty() {
                    view::verdict(world, &report, 0);
                    view::result(&report);
                    problems.push(format!("{} is not won by its solution", quest.id));
                } else if !golden(world, quest).is_some_and(|golden| golden.is_reached) {
                    problems.push(format!("{} is not golden with its own solution", quest.id));
                }
            }
            let solved = in_parallel(&wave, |quest| if stage(quest) == now { files::solve(quest) } else { Ok(()) });
            problems
                .extend(wave.iter().zip(solved).filter_map(|(quest, it)| Some(format!("{}: {}", quest.id, it.err()?))));
        }
        problems
    }

    fn broken_as_shipped(world: &World, quest: &Quest, report: &Report) -> impl Iterator<Item = String> {
        let whole = match &report.verdict {
            Verdict::Passed { .. } => Some(format!("{} is solved as shipped", quest.code)),
            Verdict::NoTool { problem } => Some(problem.clone()),
            _ => None,
        };
        let unknown = report.codes().into_iter().filter(|code| world.beast(code).is_none());
        whole.into_iter().chain(unknown.map(|code| format!("no card for {code}")).collect::<Vec<_>>())
    }

    #[test]
    #[ignore = "builds every example"]
    fn every_example_in_a_text_works() {
        files::empty_home();
        let world = world::open().unwrap();
        let briefs = world.quests().map(|quest| (quest.id.clone(), format!("{}{PAGE}", quest.stem)));
        let notes = world.regions().map(|region| (region.folder.clone(), region.notes()));
        let page = |(name, path): (String, String)| {
            format!("#[doc = include_str!({:?})]\npub mod {name} {{}}\n", files::starters().join(path))
        };
        let code: String = briefs.chain(notes).map(page).collect();
        let crates: Vec<&str> = world.crates.values().map(String::as_str).collect();
        let manifest = format!(
            "[package]\nname = \"lessons\"\nedition = \"{EDITION}\"\n[workspace]\n[dependencies]\n{}\n",
            crates.join("\n")
        );
        let pages = world.quests().map(|quest| format!("{}{PAGE}", quest.stem));
        let shown: Vec<Shown> = pages.chain(world.regions().map(Region::notes)).flat_map(shown_on).collect();
        let folder = files::exercises();
        fs::create_dir_all(folder.join("src")).unwrap();
        fs::write(folder.join("src/lib.rs"), code).unwrap();
        fs::write(folder.join("src/main.rs"), program(&shown)).unwrap();
        fs::write(folder.join("Cargo.toml"), manifest).unwrap();
        let cargo = |args: &[&str]| {
            let mut command = tool("CARGO", "cargo");
            command.args(args).args(["--quiet", "--manifest-path"]).arg(folder.join("Cargo.toml"));
            let finished = run(&mut command, BUILD_LIMIT).expect("cargo runs in time");
            assert!(finished.success, "{}{}", finished.stdout, finished.stderr);
            finished.stdout
        };
        cargo(&["test", "--doc"]);
        let stdout = cargo(&["run"]);
        let printed: Vec<&str> = stdout.split(NEXT).skip(1).collect();
        assert_eq!(printed.len(), shown.len());
        let is_wrong = |(shown, printed): &(&Shown, &str)| {
            ![printed.to_string(), printed.trim().replace('\n', " ")].iter().any(|text| same_text(text, &shown.output))
        };
        let wrong = shown.iter().zip(printed).filter(is_wrong);
        let wrong: Vec<String> =
            wrong.map(|(shown, printed)| format!("{} prints {}", shown.page, printed.trim())).collect();
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    const NEXT: &str = "=== next ===";
    const PRINTS: &str = "What does this print?";

    struct Shown {
        page: String,
        code: String,
        output: String,
    }

    fn shown_on(page: String) -> Vec<Shown> {
        let text = fs::read_to_string(files::starters().join(&page)).unwrap();
        let mut shown = Vec::new();
        let (mut section, mut sentence, mut code) = (String::new(), String::new(), String::new());
        for block in blocks(&text) {
            let output = match block {
                Block::Heading { text, .. } => {
                    section = text;
                    continue;
                }
                Block::Text(text) => {
                    sentence = text;
                    continue;
                }
                Block::Code { tag, body } if tag == "output" && section != "Task" => body,
                Block::Code { tag, body } => {
                    code = if tag == "rust" { body } else { String::new() };
                    continue;
                }
                Block::Item { text, .. } if sentence == PRINTS && text.starts_with("[x] ") && !code.is_empty() => {
                    text.split('`').skip(1).step_by(2).collect::<Vec<_>>().join(" ")
                }
                _ => continue,
            };
            shown.push(Shown { page: page.clone(), code: code.clone(), output });
        }
        shown
    }

    fn program(shown: &[Shown]) -> String {
        let run = |shown: &Shown| {
            let line = |line: &str| line.trim_start().strip_prefix("# ").unwrap_or(line).to_string();
            let code: Vec<String> = shown.code.lines().map(line).collect();
            let start = if shown.code.contains("fn main()") { "main();" } else { "" };
            format!("println!({NEXT:?});\nlet _ = std::panic::catch_unwind(|| {{\n{}\n{start}\n}});\n", code.join("\n"))
        };
        format!("#![allow(warnings)]\nfn main() {{\n{}}}\n", shown.iter().map(run).collect::<String>())
    }
}
