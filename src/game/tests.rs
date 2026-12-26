use super::commands::Step;
use super::visit::Visit;
use super::{Flow, Game, Input};
use crate::player::{Echo, GOLDEN_XP, QUIZ_XP, SEAL_XP, Save, awards, daily_xp, today};
use crate::world::{self, World};
use crate::{check, files, history};
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};
use std::{fs, thread};

const FIRST: &str = "l1_01_hello";
const SECOND: &str = "l1_02_variables";

fn new_world() -> &'static World {
    let world = world::small();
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
    let same_home = thread::Builder::new().name(thread::current().name().unwrap().to_string());
    thread::scope(|s| {
        same_home.spawn_scoped(s, move || player(&press)).unwrap();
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
    session(world, &["h", "q"]);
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
    files::empty_home();
    let world = new_world();
    let save = session(world, &["", "h", "m", "beasts", "dance", "q"]);
    assert!(save.done.is_empty() && save.hinted.contains(FIRST));
    assert_eq!((save.at.as_str(), save.beasts.values().sum()), (FIRST, 1));

    win_the_first(world);
    let save = session(world, &["a", "", "q"]);
    assert!(save.done.contains(FIRST) && save.awards.contains("first_blood") && save.echoes.contains_key(FIRST));
    assert_eq!((save.at.as_str(), save.streak), (SECOND, 1));
    assert!(save.xp > 0);
}

#[test]
fn the_game_goes_on_after_the_last_quest() {
    files::empty_home();
    let world = new_world();
    let done = world.quests().map(|quest| quest.id.clone()).collect();
    let hats = world.art.hats().map(String::from).collect();
    Save { done, hats, at: SECOND.into(), ..Save::default() }.store().unwrap();
    let save = session(world, &["skip", "", "name Olaf", "skip", "", "hat", "q"]);
    assert_eq!((save.name.as_str(), save.at.as_str()), ("Olaf", SECOND));
}

#[test]
fn saving_the_file_is_enough() {
    files::empty_home();
    let world = new_world();
    let save = live_session(world, |press| {
        press("");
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
    files::empty_home();
    let world = new_world();
    session(world, &["h", "h", "h", "q"]);
    win_the_first(world);
    let save = session(world, &["a", "", "m", "q"]);
    let quiz = if save.quiz_right.contains(FIRST) { QUIZ_XP } else { 0 };
    let trophies: u32 =
        awards(world).iter().filter(|award| save.awards.contains(&award.id)).map(|award| award.xp).sum();
    assert!(save.hinted.contains(FIRST) && trophies > 0);
    let style = save.golden.len() as u32 * GOLDEN_XP + save.seals.len() as u32 * SEAL_XP;
    assert_eq!(save.xp, world.quest(FIRST).unwrap().xp + quiz + trophies + style + daily_xp(1));
}

#[test]
fn an_own_quest_pays_nothing() {
    files::empty_home();
    let world = new_world();
    win_the_first(world);
    let mut game = Game::new(world, Input::of(&["a", ""]));
    game.is_guest = true;
    let before = game.save.clone();
    game.play(world.quest(FIRST).unwrap());
    assert!(game.save.done.contains(FIRST));
    let pay = |save: &Save| (save.xp, save.streak, save.torches, save.hats.len());
    assert_eq!((pay(&game.save), game.combo), (pay(&before), 0));
}

#[test]
fn an_own_quest_keeps_the_journey_out() {
    files::empty_home();
    let world = new_world();
    let mut visit = Visit::new(world, world.quest(FIRST).unwrap());
    let mut game = Game::new(world, Input::of(&[]));
    game.is_guest = true;
    for line in ["go 1-2", "name Olaf", "trophies", "reset"] {
        assert!(matches!(game.obey(&mut visit, line), Step::Wait));
    }
    assert!(game.save.name.is_empty() && matches!(game.obey(&mut visit, "skip"), Step::Leave(Flow::Skip)));
}

#[test]
fn an_own_quest_keeps_its_fixes_to_itself() {
    files::empty_home();
    let world = new_world();
    let quest = world.quest(FIRST).unwrap();
    history::add(quest, history::Shot::take(world, quest, &check::check(world, quest, &AtomicBool::new(false))))
        .unwrap();
    win_the_first(world);
    let mut game = Game::new(world, Input::of(&["a", ""]));
    game.is_guest = true;
    game.play(quest);
    assert!(game.save.done.contains(FIRST) && history::fixes().is_empty());
}

fn a_cleared_village(world: &World) {
    let done: BTreeSet<String> = world.region(1).unwrap().quests.iter().map(|quest| quest.id.clone()).collect();
    let save = Save { quiz_right: done.clone(), quiz_done: done.clone(), done, bonus_day: today(), ..Save::default() };
    save.store().unwrap();
}

#[test]
fn a_win_from_an_empty_file_counts_for_new_game_plus() {
    files::empty_home();
    let world = new_world();
    a_cleared_village(world);
    let save = live_session(world, |press| {
        ["plus 1", ""].into_iter().for_each(press);
        wait_until(|save| save.beasts.contains_key("output"));
        win_the_first(world);
        wait_until(|save| !save.plus.is_empty());
        ["q"].into_iter().for_each(press);
    });
    assert!(save.plus.contains(FIRST) && save.xp >= world.quest(FIRST).unwrap().xp / 2);
}

#[test]
fn a_secret_word_is_a_trophy_once() {
    files::empty_home();
    let world = new_world();
    let secret = world.secrets[0].word.as_str();
    let id = format!("secret_{secret}");
    let once = session(world, &[secret, "q"]);
    let twice = session(world, &[secret, "q"]);
    assert!(once.awards.contains(&id) && once.xp > 0);
    assert_eq!(once.xp, twice.xp);
}

#[test]
fn five_minutes_are_one_question_and_one_small_quest() {
    files::empty_home();
    let world = new_world();
    a_cleared_village(world);
    let save = session(world, &["five", "skip", "q"]);
    assert_eq!(world.quest(&save.at).unwrap().region, 1);
}

#[test]
fn a_replay_without_help_takes_the_hint_back() {
    files::empty_home();
    let save = replay_after_a_hint(new_world(), &[]);
    assert!(save.hinted.is_empty() && save.done.contains(FIRST));
}

#[test]
fn a_replay_with_our_solution_keeps_the_hint() {
    files::empty_home();
    let save = replay_after_a_hint(new_world(), &["s"]);
    assert!(save.hinted.contains(FIRST) && save.done.contains(FIRST));
}

#[test]
fn a_look_at_our_solution_is_not_the_next_quest() {
    files::empty_home();
    let world = new_world();
    win_the_first(world);
    let save = session(world, &["a", "s", "s", "", "q"]);
    assert!(save.at == SECOND && save.beasts.is_empty());
}

#[test]
fn a_quiz_cut_short_comes_back() {
    files::empty_home();
    let world = new_world();
    win_the_first(world);
    let save = session(world, &[]);
    assert!(save.done.contains(FIRST) && !save.quiz_done.contains(FIRST));
    assert!(session(world, &["", "a", "q"]).echoes[FIRST].due > today());
}

#[test]
fn restore_and_reset_ask_before_they_act() {
    files::empty_home();
    let world = new_world();
    let starter = fs::read_to_string(first_file(world)).unwrap();
    fs::write(first_file(world), "mine").unwrap();
    Save { xp: 70, ..Save::default() }.store().unwrap();

    assert_eq!(session(world, &["restore", "no", "reset", "no", "q"]).xp, 70);
    assert_eq!(fs::read_to_string(first_file(world)).unwrap(), "mine");
    session(world, &["restore", "yes", "q"]);
    assert_eq!(fs::read_to_string(first_file(world)).unwrap(), starter);
    assert_eq!(session(world, &["reset", "yes", "q"]).xp, 0);
}

#[test]
fn a_better_order_is_announced_once() {
    files::empty_home();
    let world = new_world();
    Save::parse("xp=70\nat=l1_77_hello\n").store().unwrap();
    let has_news = || Game::new(world, Input::of(&[])).moved;
    assert!(has_news());
    assert!(session(world, &["q"]).at == FIRST && !has_news());
}

#[test]
fn an_answered_echo_moves_into_the_future() {
    files::empty_home();
    let world = new_world();
    let mut save = Save { xp: 70, ..Save::default() };
    save.echoes.insert(FIRST.into(), Echo { level: 0, due: 0 });
    save.store().unwrap();
    assert!(session(world, &["", "a", "q"]).echoes[FIRST].due > today());
}
