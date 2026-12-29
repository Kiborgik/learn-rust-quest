use super::*;
use crate::ansi::strip;
use crate::check::{Hp, Report, Verdict};
use crate::drill::{self, Answer, Kind, Whose};
use crate::files;
use crate::history::{Race, Shot};
use crate::parallel::in_parallel;
use crate::player::{Chest, Gift, Save, today};
use crate::ui::{Blank, Shot as View, capture, in_window, page, stage, stays, visible};
use crate::world::{self, Quest, World};
use std::collections::BTreeSet;
use std::time::Duration;

const WINDOWS: [(usize, usize); 4] = [(46, 44), (80, 30), (120, 34), (200, 60)];
const LONG_ERROR: &str = "error[E0308]: mismatched types in a line that is much longer than any window\n --> exercises/lesson01/05_shadowing.rs:4:13\n  |\n4 |     level = level.trim().parse::<u32>().expect(\"the scroll is unreadable, and this text goes on and on\");\n  |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `&str`, found `u32`\n\n";

#[test]
fn the_goodbye_fits_into_every_window() {
    let world = world::open().unwrap();
    let save = Save { day: today(), ..old_player(world) };
    for (width, _) in WINDOWS {
        let page = capture(width - 1, || {
            goodbye(world, &save, 12, 3_000);
            press_enter(&"to go on, or ".repeat(9));
        });
        assert!(page.lines.iter().all(|line| visible(line) < width), "{width}: {:?}", page.lines);
    }
}

#[test]
fn the_map_shows_whole_names_in_a_straight_column() {
    let world = world::open().unwrap();
    for (window, region) in WINDOWS.iter().flat_map(|window| world.regions().map(move |region| (window, region))) {
        let save = Save { at: region.quests[0].id.clone(), ..Save::default() };
        let lines = in_window(*window, &|| _ = map(world, &save, region));
        let column = |line: &String, row: &str| strip(line).find(row).map(|start| visible(&strip(line)[..start]));
        let rows = world.act_of(region).regions.iter().map(|region| format!("{:>2} {}", region.number, region.name));
        let columns: BTreeSet<Option<usize>> =
            rows.map(|row| lines.iter().find_map(|line| column(line, &row))).collect();
        assert!(columns.len() == 1 && !columns.contains(&None), "{} in {window:?}: {columns:?}", region.name);
    }
}

fn misfits(name: &str, draw: &dyn Fn()) -> Vec<String> {
    let misfit = |window: &(usize, usize)| {
        let lines = in_window(*window, draw);
        let wide = lines.iter().find(|line| visible(line) >= window.0).cloned();
        let wrong = if lines.is_empty() { Some("nothing at all".to_string()) } else { wide };
        wrong.map(|line| format!("{name} in {window:?}: {line}"))
    };
    WINDOWS.iter().filter_map(misfit).collect()
}

fn all_fit<T: Sync>(things: &[T], tour: impl Fn(&T) -> Vec<Vec<String>> + Sync) {
    let wrong: Vec<String> = in_parallel(things, tour).into_iter().flatten().flatten().collect();
    assert!(wrong.is_empty(), "{} pages don't fit:\n{}", wrong.len(), wrong.join("\n"));
}

fn old_player(world: &World) -> Save {
    let mut save =
        Save { name: "Olaf the Great 1".into(), hat: "pirate".into(), xp: 60_000, streak: 120, ..Save::default() };
    save.done = world.quests().map(|quest| quest.id.clone()).collect();
    (save.quiz_right, save.golden, save.hinted) = (save.done.clone(), save.done.clone(), save.done.clone());
    save.beasts = world.beasts.iter().map(|beast| (beast.code.clone(), 1_000)).collect();
    save.hats = world.art.hats().map(String::from).collect();
    for beast in &world.beasts {
        save.beaten.extend((0..3).map(|quest| format!("{} {quest}", beast.code)));
    }
    save.taught = save.done.iter().map(|id| (id.clone(), "A long sentence about it ".repeat(4))).collect();
    save.tries = save.done.iter().map(|id| (id.clone(), 100)).collect();
    save.days.insert(today().to_string(), 9);
    save.feel([900, 800, 700, 600]);
    save
}

fn last(world: &World) -> &Quest {
    world.quests().filter(|quest| !quest.boss).last().unwrap()
}

#[test]
fn every_page_about_you_fits_into_every_window() {
    files::empty_home();
    let world = world::open().unwrap();
    let old = old_player(world);
    all_fit(&[Save::default(), old_player(world)], |save| {
        vec![
            misfits("me", &|| _ = me(world, save)),
            misfits("reef", &|| _ = reef(world, save)),
            misfits("spell search", &|| spells(world, save, "a", world.region(1).unwrap())),
            misfits("monster book", &|| bestiary(world, save)),
            misfits("monster", &|| beast(world, save, &world.beasts[0])),
            misfits("trophies", &|| trophies(world, save)),
            misfits("campfire", &|| _ = campfire(world, save, Duration::from_secs(9))),
            misfits("rank up", &|| _ = rank_up(world, save, 0)),
            misfits("the end", &|| the_end(world, save)),
            misfits("parade", &|| _ = parade(world, &old, world.acts.first())),
            misfits("welcome", &|| _ = welcome(world)),
            misfits("skins", &skins),
        ]
    });
    all_fit(&world.regions().collect::<Vec<_>>(), |region| {
        vec![
            misfits(&region.name, &|| _ = map(world, &old, region)),
            misfits(&region.name, &|| _ = sky(world, &old, region)),
            misfits(&region.name, &|| spells(world, &old, &region.number.to_string(), region)),
            misfits(&region.name, &|| _ = region_cleared(world, &old, region)),
            misfits(&region.name, &|| _ = code(world, &old, region)),
        ]
    });
}

#[test]
fn every_quest_fits_into_every_window() {
    let world = world::open().unwrap();
    let (new, old) = (Save::default(), old_player(world));
    all_fit(&world.quests().collect::<Vec<_>>(), |quest| {
        let lesson = misfits(&quest.id, &|| fight(world, &new, quest, None).lesson());
        let mut wrong = vec![lesson, misfits(&quest.id, &|| solution(world, &old, quest))];
        if quest.boss {
            wrong.push(misfits(&quest.id, &|| _ = entrance(world, &new, quest)));
            wrong.push(misfits(&quest.id, &|| pack(world, &old, quest)));
            wrong.push(misfits(&quest.id, &|| swear(quest)));
        }
        wrong
    });
}

fn fight<'a>(world: &'a World, save: &'a Save, quest: &'a Quest, now: Option<State<'a>>) -> Fight<'a> {
    Fight {
        world,
        save,
        quest,
        tries: 12,
        hints: 0,
        turn: Turn::Saved,
        heat: 3,
        known: None,
        is_first_meeting: true,
        asked: Some("What does this line do? Say it in your own words."),
        voice: "The errors get smaller, and my claws get bigger, or is it only the light in here?",
        race: None,
        before: None,
        now,
    }
}

#[test]
fn a_fight_fits_into_every_window() {
    let world = world::open().unwrap();
    let save = old_player(world);
    let report: Report = Verdict::WontBuild { output: LONG_ERROR.repeat(3) }.into();
    let hp = Hp { left: 3, total: 9, unit: "compiler error".into() };
    let race = Race {
        rival: "Olaf the Gre".into(),
        theirs: vec![(3, 2), (1, 1), (0, 0)],
        own: vec![(3, 1)],
        is_record: false,
    };
    let quests: Vec<&Quest> = world.quests().filter(|quest| quest.boss).chain([last(world)]).collect();
    all_fit(&quests, |quest| {
        let now = State { report: &report, hp: &hp };
        let fight = Fight { race: Some(&race), before: Some(now), ..fight(world, &save, quest, Some(now)) };
        vec![misfits(&quest.id, &|| _ = fight.result(false))]
    });
    let long = "loading words.cfg: bad number for level: ".repeat(6);
    let reports: [Report; 4] = [
        Verdict::WrongOutput { expected: String::new(), got: long.clone() }.into(),
        Verdict::WrongOutput { expected: format!("a\n{long}\nb"), got: long.clone() }.into(),
        Verdict::Crashed { output: long.clone() }.into(),
        Verdict::TestsFailed { output: long }.into(),
    ];
    all_fit(&reports, |report| {
        let fight = fight(world, &save, last(world), Some(State { report, hp: &hp }));
        vec![misfits(&format!("{:?}", report.verdict), &|| _ = fight.result(false))]
    });
}

#[test]
fn the_last_blow_stays_until_it_is_seen() {
    let world = world::open().unwrap();
    let save = old_player(world);
    let broken: Report = Verdict::WontBuild { output: LONG_ERROR.into() }.into();
    let won = Report { rounds: vec![true; 3], ..Verdict::Passed { output: String::new() }.into() };
    let [full, empty] = [3, 0].map(|left| Hp { left, total: 3, unit: "compiler error".into() });
    let place = page(&[View::BIG], &|shot| stage(&Blank, shot)).unwrap();
    for quest in [last(world), world.quests().find(|quest| quest.boss).unwrap()] {
        let now = Some(State { report: &won, hp: &empty });
        let before = Some(State { report: &broken, hp: &full });
        let film = Fight { before, ..fight(world, &save, quest, now) }.finish(place).unwrap();
        let time = stays(&*film);
        assert!(time >= Duration::from_millis(500), "{} stays {time:?}", quest.id);
    }
}

#[test]
fn every_question_fits_into_every_window() {
    let world = world::open().unwrap();
    let save = old_player(world);
    let fact = world.facts.iter().max_by_key(|(fact, _)| fact.len()).cloned();
    all_fit(&[Gift::Xp(40), Gift::Torch, Gift::Hat("propeller".into())], |gift| {
        vec![misfits("chest", &|| _ = chest(world, &Chest { gift: gift.clone(), fact: fact.clone() }))]
    });
    let (text, note) = ("a long answer ".repeat(20), LONG_ERROR.lines().next().unwrap_or_default().repeat(3));
    all_fit(&(0..40).collect::<Vec<u64>>(), |seed| {
        let question = drill::any(world, &save, Whose::Ours, *seed).unwrap();
        let (lead, voice, from) = ("SOMETHING COMES", "Hm.", 10);
        let given = if let Kind::Order { lines, .. } = &question.kind { (0..lines.len()).collect() } else { vec![0] };
        let wrong = Answer { given, text: text.clone(), note: note.clone(), is_right: false };
        let page =
            |answer| Encounter { world, save: &save, lead, question: &question, answer, from, voice, dungeon: None };
        vec![
            misfits(&question.title, &|| _ = page(None).page()),
            misfits(&question.title, &|| _ = page(Some(&wrong)).page()),
        ]
    });
}

#[test]
fn old_tries_fit_into_every_window() {
    let world = world::open().unwrap();
    let quest = last(world);
    let shot = |distance| Shot {
        time: 0,
        distance,
        line: 3,
        codes: world.beasts.iter().take(4).map(|beast| beast.code.clone()).collect(),
        files: vec![(quest.open.clone(), "let a = 1;".repeat(30))],
    };
    let shots = [shot((3, 22)), shot((1, 4)), shot((0, 0))];
    all_fit(&[shots], |shots| vec![misfits("tries", &|| _ = tries(world, quest, shots))]);
}
