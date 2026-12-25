use super::{Game, Input};
use crate::files;
use crate::player::{Echo, QUIZ_XP, Save, awards, daily_xp, today};
use crate::world::{self, World};
use std::path::PathBuf;
use std::time::{Duration, Instant};
use std::{fs, thread};

const FIRST: &str = "l1_01_hello";
const SECOND: &str = "l1_02_variables";

fn new_world() -> &'static World {
    let world = world::open().unwrap();
    files::sync(world).unwrap();
    world
}

fn session(world: &'static World, lines: &[&str]) -> Save {
    Game::new(world, Input::of(lines)).run(None, &[]);
    Save::load()
}

fn live_session(world: &'static World, player: impl FnOnce(&dyn Fn(&str)) + Send) -> Save {
    let (keyboard, input) = Input::open();
    let press = move |line: &str| keyboard.send(line.to_string()).unwrap();
    thread::scope(|s| {
        s.spawn(move || player(&press));
        Game::new(world, input).run(None, &[]);
    });
    Save::load()
}

fn wait_until(ready: fn(&Save) -> bool) {
    let start = Instant::now();
    while !ready(&Save::load()) {
        assert!(start.elapsed() < Duration::from_secs(60), "the game never got there");
        thread::sleep(Duration::from_millis(50));
    }
}

fn replay_after_a_hint(world: &'static World, help: &[&str]) -> Save {
    session(world, &["", "h", "q"]);
    win_the_first(world);
    session(world, &["a", "", "q"]);
    assert!(session(world, &["go 1-1", "", "q"]).hinted.contains(FIRST));

    files::restore(world, world.quest(FIRST).unwrap()).unwrap();
    live_session(world, |press| {
        ["go 1-1", ""].into_iter().for_each(press);
        wait_until(|save| !save.beasts.is_empty());
        help.iter().copied().for_each(press);
        win_the_first(world);
        ["", "q"].into_iter().for_each(press);
    })
}

fn win_the_first(world: &World) {
    let output = world.quest(FIRST).unwrap().brief.expected_output().unwrap();
    fs::write(first_file(world), format!("fn main() {{\n    print!(\"{{}}\", {output:?});\n}}\n")).unwrap();
}

fn first_file(world: &World) -> PathBuf {
    files::exercises().join(&world.quest(FIRST).unwrap().open)
}

#[test]
fn a_new_player_fails_first_and_wins_then() {
    let _home = files::empty_home();
    let world = new_world();
    let save = session(world, &["", "", "h", "m", "beasts", "dance", "q"]);
    assert!(save.done.is_empty() && save.hinted.contains(FIRST));
    assert_eq!((save.at.as_str(), save.beasts.values().sum()), (FIRST, 1));

    win_the_first(world);
    let save = session(world, &["a", "", "q"]);
    assert!(save.done.contains(FIRST) && save.awards.contains("first_blood") && save.echoes.contains_key(FIRST));
    assert_eq!((save.at.as_str(), save.streak), (SECOND, 1));
    assert!(save.xp > 0);
}

#[test]
fn saving_the_file_is_enough() {
    let _home = files::empty_home();
    let world = new_world();
    let save = live_session(world, |press| {
        ["", ""].into_iter().for_each(press);
        wait_until(|save| !save.beasts.is_empty());
        win_the_first(world);
        wait_until(|save| !save.done.is_empty());
        ["a", "", "q"].into_iter().for_each(press);
    });
    assert_eq!(save.tries.get(FIRST), Some(&1));
    assert!(save.first_try.contains(FIRST) && save.at == SECOND);
}

#[test]
fn a_hint_costs_nothing() {
    let _home = files::empty_home();
    let world = new_world();
    session(world, &["", "h", "h", "h", "q"]);
    win_the_first(world);
    let save = session(world, &["a", "", "m", "q"]);
    let quiz = if save.quiz_right.contains(FIRST) { QUIZ_XP } else { 0 };
    let trophies: u32 =
        awards(world).iter().filter(|award| save.awards.contains(&award.id)).map(|award| award.xp).sum();
    assert!(save.hinted.contains(FIRST) && trophies > 0);
    assert_eq!(save.xp, world.quest(FIRST).unwrap().xp + quiz + trophies + daily_xp(1));
}

#[test]
fn a_replay_without_help_takes_the_hint_back() {
    let _home = files::empty_home();
    let save = replay_after_a_hint(new_world(), &[]);
    assert!(save.hinted.is_empty() && save.done.contains(FIRST));
}

#[test]
fn a_replay_with_our_solution_keeps_the_hint() {
    let _home = files::empty_home();
    let save = replay_after_a_hint(new_world(), &["s"]);
    assert!(save.hinted.contains(FIRST) && save.done.contains(FIRST));
}

#[test]
fn a_look_at_our_solution_is_not_the_next_quest() {
    let _home = files::empty_home();
    let world = new_world();
    win_the_first(world);
    let save = session(world, &["", "a", "s", "s", "", "q"]);
    assert!(save.at == SECOND && save.beasts.is_empty());
}

#[test]
fn a_quiz_cut_short_comes_back() {
    let _home = files::empty_home();
    let world = new_world();
    win_the_first(world);
    let save = session(world, &[""]);
    assert!(save.done.contains(FIRST) && !save.quiz_done.contains(FIRST));
    assert!(session(world, &["", "a", "q"]).echoes[FIRST].due > today());
}

#[test]
fn restore_and_reset_ask_before_they_act() {
    let _home = files::empty_home();
    let world = new_world();
    let starter = fs::read_to_string(first_file(world)).unwrap();
    fs::write(first_file(world), "mine").unwrap();
    Save { xp: 70, ..Save::default() }.store().unwrap();

    assert_eq!(session(world, &["restore", "no", "reset", "no", "q"]).xp, 70);
    assert_eq!(fs::read_to_string(first_file(world)).unwrap(), "mine");
    session(world, &["restore", "yes", "q"]);
    assert_eq!(fs::read_to_string(first_file(world)).unwrap(), starter);
    assert_eq!(session(world, &["reset", "yes", "", "q"]).xp, 0);
}

#[test]
fn a_better_order_is_announced_once() {
    let _home = files::empty_home();
    let world = new_world();
    Save::parse("xp=70\nat=l1_77_hello\n").store().unwrap();
    let save = session(world, &["h", "q"]);
    assert!(save.at == FIRST && save.hinted.is_empty());
    assert!(session(world, &["h", "q"]).hinted.contains(FIRST));
}

#[test]
fn an_answered_echo_moves_into_the_future() {
    let _home = files::empty_home();
    let world = new_world();
    let mut save = Save { xp: 70, ..Save::default() };
    save.echoes.insert(FIRST.into(), Echo { level: 0, due: 0 });
    save.store().unwrap();
    assert!(session(world, &["", "a", "q"]).echoes[FIRST].due > today());
}
