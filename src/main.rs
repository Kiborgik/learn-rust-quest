#[macro_use]
mod ui;

mod ansi;
mod check;
mod chronicle;
mod date;
mod dice;
mod diff;
mod drill;
mod files;
mod game;
mod history;
mod lex;
mod maker;
mod parallel;
mod player;
mod scene;
mod view;
mod world;

use game::reset::{CANCELLED, full_reset, is_yes, print_reset_warning, report_reset};
use game::{Game, Input};
use player::Save;
use std::process::ExitCode;
use std::sync::atomic::AtomicBool;
use std::thread::sleep;
use std::time::Duration;
use std::{env, io};
use world::{Quest, World};

const HOME: &str = "--home=";
const USAGE: &[(&str, &str)] = &[
    ("cargo run", "play"),
    ("cargo run -- go 9", "play from a quest or region: go 3-2, go 9, go traits"),
    ("cargo run -- check 3-2", "check one quest and stop (without a number: your current quest)"),
    ("cargo run -- map", "show the world map and your trophies"),
    ("cargo run -- make bakery", "make a quest of your own, or check it"),
    ("cargo run -- play bakery", "play a quest of your own"),
    ("cargo run -- show E0382", "look at a monster and its film, a hat, or hear a tune"),
    ("cargo run -- reset", "start again from zero (it asks you first, or use --yes)"),
    ("cargo run -- --plain", "no colors, no animation (or set NO_COLOR=1)"),
    ("cargo run -- --home=DIR", "keep your save and files in another folder"),
];

fn main() -> ExitCode {
    let (flags, words): (Vec<String>, Vec<String>) = env::args().skip(1).partition(|a| a.starts_with('-'));
    let has = |names: &[&str]| flags.iter().any(|f| names.contains(&f.as_str()));
    ui::init(has(&["--plain"]));
    if let Some(folder) = flags.iter().find_map(|f| f.strip_prefix(HOME)) {
        files::set_home(folder);
    }
    let command = if has(&["--help", "-h"]) { "help" } else { words.first().map_or("play", String::as_str) };
    let place = words[1.min(words.len())..].join(" ");
    let result = run(command, &place, has(&["--yes", "-y"]));
    ui::leave();
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(problem) => {
            eprintln!("{problem}");
            ExitCode::FAILURE
        }
    }
}

fn run(command: &str, place: &str, sure: bool) -> Result<bool, String> {
    if command == "help" {
        USAGE.iter().for_each(|(usage, what)| println!("{usage:<24} {what}"));
        println!("\nYour old files are kept in {}/ after a reset or restore.", files::BACKUP);
        return Ok(true);
    }
    let world = world::open()?;
    let synced = files::sync(world).map_err(|e| format!("Could not set up exercises/: {e}"))?;
    if synced.created > 0 {
        out!("{}", ui::soft(format!("Copied {} files to exercises/.", synced.created)));
    }
    let mut save = Save::load();
    save.heal(world);
    ui::wear(&save.skin);
    match command {
        "make" => game::own::make(place),
        "play" if !place.is_empty() => _ = Game::new(world, Input::listen()).play_as_guest(place),
        "play" => Game::new(world, Input::listen()).run(None, &synced.updated),
        "go" => Game::new(world, Input::listen()).run(Some(find(world, &save, place)?), &synced.updated),
        "check" => return Ok(check_once(world, find(world, &save, place)?)),
        "map" => {
            let here = world.quest(&save.at).or_else(|| world.quests().next()).ok_or("The map is empty.")?;
            view::map(world, &save, world.region_of(here));
        }
        "show" => return Ok(show(world, place)),
        "reset" => return Ok(reset(world, &save, sure)),
        other => return Err(format!("I don't know `{other}`. Try `cargo run -- help`.")),
    }
    Ok(true)
}

fn find(world: &'static World, save: &Save, place: &str) -> Result<&'static Quest, String> {
    if place.is_empty() {
        let here = world.quest(&save.at).or_else(|| save.upcoming(world, 0));
        return here.ok_or_else(|| "You solved everything. Name a quest, like `3-2`.".into());
    }
    let there = save.quest_at(world, place);
    there.ok_or_else(|| format!("No quest or region called `{place}`. See `cargo run -- map`."))
}

fn show(world: &World, name: &str) -> bool {
    if let Some(Ok(tune)) = world.tunes.get(name).map(|notes| notes.parse::<ui::Tune>()) {
        tune.play();
        sleep(Duration::from_secs(2));
        return true;
    }
    let shown = view::show(world, name);
    match &shown {
        Some(show) => ui::play(&*show.film, show.stage, &|| false),
        None => out!("There is no monster, hat or tune called `{name}`."),
    }
    shown.is_some()
}

fn check_once(world: &World, quest: &Quest) -> bool {
    let report = check::check(world, quest, &AtomicBool::new(false));
    out!("{} {}", ui::bold(&quest.code), quest.brief.title);
    view::verdict(world, &report, 0);
    view::result(&report);
    report.passed()
}

fn reset(world: &World, save: &Save, sure: bool) -> bool {
    let sure = sure || {
        print_reset_warning(world, save);
        let mut answer = String::new();
        io::stdin().read_line(&mut answer).is_ok() && is_yes(&answer)
    };
    if !sure {
        out!("{}", ui::good(CANCELLED));
        return true;
    }
    report_reset(full_reset(world))
}
