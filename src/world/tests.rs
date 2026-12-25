use super::{Block, Quest, World, open, without_number};
use crate::lex::{self, Kind};
use crate::player::RANKS;
use crate::{check, files};
use std::collections::BTreeSet;
use std::fs;

const DOC_TEST: &str = "/// ```";

fn world() -> &'static World {
    open().expect("the world loads")
}

fn no_twins(names: impl IntoIterator<Item = impl Into<String>>) {
    let mut seen = BTreeSet::new();
    for name in names {
        let name = name.into();
        assert!(seen.insert(name.clone()), "{name} is there twice");
    }
}

fn words(text: &str) -> impl Iterator<Item = String> {
    text.split(|c: char| !c.is_alphanumeric() && c != '_').map(String::from)
}

fn new_code(quest: &Quest) -> String {
    let mut code = String::new();
    for block in &quest.brief.solution {
        let Block::Code { body, .. } = block else { continue };
        for line in body.lines().filter_map(|line| line.strip_prefix('+')) {
            code = code + "\n" + line;
        }
    }
    code
}

#[test]
fn every_name_is_unique() {
    let world = world();
    no_twins(world.quests().map(|quest| &quest.id));
    no_twins(world.quests().map(|quest| &quest.brief.title));
    no_twins(world.regions().map(|region| &region.folder));
    no_twins(world.regions().map(|region| &region.name));
    no_twins(world.regions().map(|region| region.trophy.name.as_str()).chain(RANKS.iter().map(|rank| rank.name)));
    no_twins(world.beasts.iter().map(|beast| &beast.code));
    no_twins(world.beasts.iter().map(|beast| &beast.name));
}

#[test]
fn a_quest_is_found_under_an_old_number() {
    let world = world();
    for region in world.regions() {
        no_twins(region.quests.iter().filter_map(|quest| without_number(&quest.id)).map(|(_, name)| name));
    }
    let first = world.quests().next().unwrap();
    assert!(world.moved("l1_77_hello").is_some_and(|quest| quest.id == first.id));
    let others = [first.id.as_str(), "l2_77_hello", "first_blood", "no_hints_l1", "E0382"];
    assert!(others.iter().all(|id| world.moved(id).is_none()));
}

#[test]
fn every_region_has_notes_and_ends_with_a_boss() {
    for region in world().regions() {
        let bosses: Vec<usize> = (0..region.quests.len()).filter(|&i| region.quests[i].boss).collect();
        assert_eq!(bosses, [region.quests.len() - 1], "{}", region.name);
        assert!(files::starters().join(region.notes()).is_file(), "{} has no notes", region.name);
    }
}

#[test]
fn every_boss_fights_in_its_own_way() {
    let bosses = || world().quests().filter(|quest| quest.boss);
    no_twins(bosses().filter_map(|boss| boss.fight()).map(|fight| fight.unit));
    for boss in bosses() {
        assert!(boss.brief.art.is_some(), "{} has no picture", boss.id);
    }
}

#[test]
fn stages_follow_each_other() {
    for region in world().regions() {
        let stages: Vec<u32> = region.quests.iter().filter_map(|quest| quest.brief.settings.stage).collect();
        assert!(stages.iter().copied().eq(1..=stages.len() as u32), "{}: {stages:?}", region.name);
    }
}

#[test]
fn no_check_hides_the_function_it_calls() {
    let in_name = |c: char| c.is_ascii_alphanumeric() || c == '_';
    for quest in world().quests() {
        let checks = quest.brief.checks.as_deref().unwrap_or_default();
        for name in checks.lines().filter(|line| !line.is_empty() && line.chars().all(in_name)) {
            let call = format!("{name}(");
            let calls = checks.match_indices(&call).map(|(at, _)| &checks[..at]);
            let hidden = calls.filter(|before| !before.ends_with(|c| in_name(c) || c == '.' || c == ':')).count();
            assert_eq!(hidden, 0, "{}: the test {name} hides a function", quest.id);
        }
    }
}

#[test]
fn the_page_names_every_word_it_asks_for() {
    for quest in world().quests() {
        let pieces = files::pieces(world(), quest).unwrap();
        let page = pieces.iter().find(|piece| piece.path == format!("{}.md", quest.stem)).unwrap();
        let page = String::from_utf8_lossy(&page.data);
        for word in quest.brief.settings.must.iter().flat_map(|choice| choice[0].split(' ')) {
            assert!(page.contains(word), "{}: the page never says `{word}`", quest.id);
        }
    }
}

#[test]
fn a_solution_only_uses_what_a_page_has_shown() {
    let read = |path: String| fs::read_to_string(files::starters().join(path)).unwrap();
    let mut shown = BTreeSet::new();
    let mut surprises = Vec::new();
    for region in world().regions() {
        shown.extend(words(&read(region.notes())));
        for quest in &region.quests {
            let page = read(format!("{}.md", quest.stem));
            shown.extend(page.split("\n## ").filter(|part| !part.starts_with("Solution")).flat_map(words));
            for piece in files::pieces(world(), quest).unwrap() {
                shown.extend(words(&String::from_utf8_lossy(&piece.data)));
            }
            let code = new_code(quest);
            let tokens = lex::tokens(&code);
            let (used, own): (Vec<_>, Vec<_>) = tokens.windows(2).partition(|pair| match pair[1].0 {
                Kind::Macro => true,
                Kind::Name => [".", ":"].contains(&pair[0].1),
                _ => false,
            });
            shown.extend(own.iter().flat_map(|pair| words(pair[1].1)));
            let names = used.iter().map(|pair| pair[1].1.trim_end_matches('!'));
            surprises.extend(names.filter(|name| !shown.contains(*name)).map(|name| format!("{} {name}", quest.id)));
        }
    }
    assert!(surprises.is_empty(), "our solutions use what no page has shown: {surprises:#?}");
}

#[test]
fn every_quest_can_be_judged() {
    for quest in world().quests() {
        let pieces = files::pieces(world(), quest).unwrap_or_else(|problem| panic!("{}: {problem}", quest.id));
        assert!(pieces.iter().any(|piece| piece.path == quest.open), "{} has nothing to open", quest.id);
        let foe = check::foe(quest, &pieces);
        let has_doc_tests = pieces.iter().any(|piece| String::from_utf8_lossy(&piece.data).contains(DOC_TEST));
        assert!(foe.tests + foe.lines > 0 || has_doc_tests, "nothing checks {}", quest.id);
    }
}
