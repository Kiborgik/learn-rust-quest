use super::{World, open};
use crate::player::RANKS;
use crate::{check, files};
use std::collections::BTreeSet;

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
fn every_quest_can_be_judged() {
    for quest in world().quests() {
        let pieces = files::pieces(world(), quest).unwrap_or_else(|problem| panic!("{}: {problem}", quest.id));
        assert!(pieces.iter().any(|piece| piece.path == quest.open), "{} has nothing to open", quest.id);
        let foe = check::foe(quest, &pieces);
        let has_doc_tests = pieces.iter().any(|piece| String::from_utf8_lossy(&piece.data).contains(DOC_TEST));
        assert!(foe.tests + foe.lines > 0 || has_doc_tests, "nothing checks {}", quest.id);
    }
}
