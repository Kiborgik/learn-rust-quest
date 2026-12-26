use super::{Block, Quest, World, open, without_number};
use crate::date::Date;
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
fn every_quest_has_its_star() {
    let world = world();
    for region in world.regions() {
        let (name, drawing) =
            world.figures.get(&region.folder).unwrap_or_else(|| panic!("{} has no figure", region.name));
        let mut stars: Vec<char> = drawing.iter().flat_map(|row| row.chars()).filter(char::is_ascii_digit).collect();
        stars.sort_by_key(|star| (star.to_digit(10).unwrap() + 9) % 10);
        let wanted: Vec<char> = "1234567890".chars().take(region.quests.len()).collect();
        assert_eq!(stars, wanted, "{name}");
        assert!(drawing.len() <= 6 && super::width(drawing) <= 17, "{name} is too big");
    }
}

#[test]
fn every_region_shows_code_of_the_game() {
    let world = world();
    for region in world.regions() {
        let sample = world.samples.get(&region.folder).unwrap_or_else(|| panic!("{} shows no code", region.name));
        let source = fs::read_to_string(files::repo().join(&sample.file)).unwrap().replace("\r\n", "\n");
        let found: Option<Vec<&str>> = sample.items.iter().map(|item| lex::find(&source, item)).collect();
        let code =
            found.unwrap_or_else(|| panic!("{}: {:?} is not in {}", region.name, sample.items, sample.file)).concat();
        assert!(code.lines().count() <= 32, "{}: {:?} is too long", region.name, sample.items);
        if let Some((new, old)) = &sample.change {
            assert_eq!((code.matches(old).count(), code.contains(new)), (1, false), "{}: {old}", region.name);
        }
    }
}

#[test]
fn every_season_has_a_real_hat() {
    let world = world();
    for season in &world.seasons {
        assert!(!world.art.hat(&season.hat).is_empty() && !season.falls.is_empty(), "{}", season.name);
    }
    let name = |month, day| world.season(Date { year: 2027, month, day }).map(|season| season.name.as_str());
    assert_eq!(
        [name(12, 30), name(1, 1), name(1, 3), name(7, 7)],
        [Some("Winter"), Some("New Year"), Some("Winter"), None]
    );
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
fn every_solution_shows_whole_items() {
    for quest in world().quests() {
        let files = files::solution(world(), quest).unwrap_or_else(|problem| panic!("{}: {problem}", quest.id));
        let is_new = |file: &files::Solved| {
            let shipped = lex::items(&file.shipped);
            lex::items(&file.solved).iter().any(|item| !shipped.contains(item))
        };
        let code = files.iter().filter(|file| file.path.ends_with(".rs")).collect::<Vec<_>>();
        assert!(!files.is_empty() && code.iter().all(|file| is_new(file)), "{} shows no change", quest.id);
    }
}

#[test]
fn every_quest_gives_a_skill() {
    no_twins(world().quests().map(|quest| quest.brief.settings.skill.name.to_lowercase()));
    for quest in world().quests() {
        let skill = &quest.brief.settings.skill;
        let is_short = (2..=28).contains(&skill.name.len()) && (20..=90).contains(&skill.sentence.len());
        assert!(is_short, "{}: {} | {}", quest.id, skill.name, skill.sentence);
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
