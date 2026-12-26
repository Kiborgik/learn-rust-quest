use super::Save;
use crate::world::{Quest, Region, World};

#[derive(Clone, Copy)]
pub enum Rule {
    FirstQuest,
    Boss(u32),
    NoHints(u32),
    AllQuizzes(u32),
    Through(u32),
    Everything,
    Streak(u32),
    FirstTry(u32),
    Beasts(u32),
    Echoes(u32),
    Tame(u32),
    Golden(u32),
    Seals(u32),
    Plus(u32),
    Taught(u32),
    Facts(u32),
    Secret,
}

pub struct Award {
    pub id: String,
    pub name: String,
    pub about: String,
    pub xp: u32,
    pub rule: Rule,
    pub region: Option<u32>,
}

const SECRET_XP: u32 = 10;

type Milestone = (&'static str, &'static str, &'static str, u32, Rule);

const MILESTONES: &[Milestone] = &[
    ("first_blood", "First Blood", "Finish your first quest", 25, Rule::FirstQuest),
    ("streak_3", "Three in a Row", "Win something 3 days in a row", 50, Rule::Streak(3)),
    ("streak_7", "A Good Habit", "Win something 7 days in a row", 150, Rule::Streak(7)),
    ("streak_30", "A Month of Rust", "Win something 30 days in a row", 500, Rule::Streak(30)),
    ("first_try_10", "Sharpshooter", "Solve 10 quests on the first try", 100, Rule::FirstTry(10)),
    ("first_try_50", "Friend of the Compiler", "Solve 50 quests on the first try", 300, Rule::FirstTry(50)),
    ("beasts_10", "Monster Notes", "Meet 10 different compiler errors", 50, Rule::Beasts(10)),
    ("beasts_30", "Monster Expert", "Meet 30 different compiler errors", 200, Rule::Beasts(30)),
    ("echoes_25", "Good Memory", "Answer 25 echoes right", 100, Rule::Echoes(25)),
    ("echoes_200", "Perfect Memory", "Answer 200 echoes right", 400, Rule::Echoes(200)),
    ("tame_1", "Animal Friend", "Tame a monster: beat it in three quests", 25, Rule::Tame(1)),
    ("tame_15", "Monster Zoo", "Tame 15 monsters", 200, Rule::Tame(15)),
    ("golden_10", "Gold Digger", "Reach 10 golden goals", 50, Rule::Golden(10)),
    ("golden_100", "Heart of Gold", "Reach 100 golden goals", 300, Rule::Golden(100)),
    ("seals_50", "Clean Claws", "Get 50 seals for style", 100, Rule::Seals(50)),
    ("plus_7", "From Nothing", "Win 7 quests that start with an empty file", 200, Rule::Plus(7)),
    ("taught_10", "Good Teacher", "Explain 10 skills to the apprentice", 100, Rule::Taught(10)),
    ("facts_20", "Storyteller", "Find 20 true stories in chests", 100, Rule::Facts(20)),
    ("halfway", "Local Hero", "Clear Act I", 150, Rule::Through(6)),
    ("core_complete", "Core Rust", "Clear Acts I and II", 300, Rule::Through(12)),
    ("workshop", "Master of Tools", "Clear Acts I to III", 350, Rule::Through(18)),
    ("capstone", "Ship It", "Clear Acts I to IV", 400, Rule::Through(26)),
    ("true_rustacean", "True Rustacean", "Clear everything", 500, Rule::Everything),
];

pub fn awards(world: &World) -> Vec<Award> {
    let own = |region: &Region| {
        let n = region.number;
        let boss = region.boss().map_or("the boss", |b| &b.brief.title);
        let award = |id: String, name: &str, about: String, xp, rule| Award {
            id,
            name: name.into(),
            about,
            xp,
            rule,
            region: Some(n),
        };
        let place = &region.name;
        [
            award(region.trophy.id.clone(), &region.trophy.name, format!("Beat {boss}"), 50, Rule::Boss(n)),
            award(
                format!("no_hints_l{n}"),
                "No Help Needed",
                format!("Clear {place} without a hint"),
                75,
                Rule::NoHints(n),
            ),
            award(
                format!("big_brain_l{n}"),
                "Big Brain",
                format!("Answer every quiz in {place} right"),
                75,
                Rule::AllQuizzes(n),
            ),
        ]
    };
    let milestones = MILESTONES.iter().map(|&(id, name, about, xp, rule)| Award {
        id: id.into(),
        name: name.into(),
        about: about.into(),
        xp,
        rule,
        region: None,
    });
    let secrets = world.secrets.iter().map(|secret| Award {
        id: format!("secret_{}", secret.word),
        name: secret.trophy.clone(),
        about: format!("You said `{}`", secret.word),
        xp: SECRET_XP,
        rule: Rule::Secret,
        region: None,
    });
    world.regions().flat_map(own).chain(milestones).chain(secrets).collect()
}

pub fn earned(world: &World, save: &Save, rule: Rule) -> bool {
    let done = |q: &Quest| save.done.contains(&q.id);
    let all_in = |n: u32, test: &dyn Fn(&Quest) -> bool| world.region(n).is_some_and(|r| r.quests.iter().all(test));
    let through = |n: u32| {
        let last = world.regions().position(|r| r.number == n);
        last.is_some_and(|last| world.regions().take(last + 1).flat_map(|r| &r.quests).all(done))
    };
    let enough = |count: usize, n: u32| count >= n as usize;
    match rule {
        Rule::FirstQuest => !save.done.is_empty(),
        Rule::Boss(n) => all_in(n, &|q| !q.boss || done(q)),
        Rule::NoHints(n) => all_in(n, &|q| done(q) && !save.hinted.contains(&q.id)),
        Rule::AllQuizzes(n) => all_in(n, &|q| save.quiz_right.contains(&q.id)),
        Rule::Through(n) => through(n),
        Rule::Everything => world.quests().all(done),
        Rule::Streak(n) => save.best_streak >= n,
        Rule::Echoes(n) => save.echoes_right >= n,
        Rule::FirstTry(n) => enough(save.first_try.len(), n),
        Rule::Beasts(n) => enough(save.beasts.len(), n),
        Rule::Tame(n) => enough(world.beasts.iter().filter(|beast| save.is_tame(&beast.code)).count(), n),
        Rule::Golden(n) => enough(save.golden.len(), n),
        Rule::Seals(n) => enough(save.seals.len(), n),
        Rule::Plus(n) => enough(save.plus.len(), n),
        Rule::Taught(n) => enough(save.taught.len(), n),
        Rule::Facts(n) => enough(save.facts.len(), n),
        Rule::Secret => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world;
    use std::collections::BTreeSet;

    fn winner(world: &World) -> Save {
        let all: BTreeSet<String> = world.quests().map(|quest| quest.id.clone()).collect();
        Save { done: all.clone(), quiz_right: all, ..Save::default() }
    }

    #[test]
    fn award_ids_are_unique() {
        let awards = awards(world::open().unwrap());
        let ids: BTreeSet<&str> = awards.iter().map(|award| award.id.as_str()).collect();
        assert_eq!(ids.len(), awards.len());
    }

    #[test]
    fn every_act_ends_with_an_award() {
        let world = world::open().unwrap();
        let ends = world.acts.split_last().unwrap().1.iter().filter_map(|act| act.regions.last());
        for end in ends {
            let marks_the_end = |milestone: &Milestone| matches!(milestone.4, Rule::Through(n) if n == end.number);
            assert!(MILESTONES.iter().any(marks_the_end), "no award after {}", end.name);
        }
        assert!(MILESTONES.iter().any(|milestone| matches!(milestone.4, Rule::Everything)));
    }

    #[test]
    fn a_perfect_run_earns_every_region_award() {
        let world = world::open().unwrap();
        let save = winner(world);
        for award in awards(world).iter().filter(|award| award.region.is_some()) {
            assert!(earned(world, &save, award.rule), "{} is missing", award.id);
        }
        assert!(earned(world, &save, Rule::Everything) && earned(world, &save, Rule::Through(26)));
    }

    #[test]
    fn a_hint_or_a_gap_costs_the_award() {
        let world = world::open().unwrap();
        let mut save = winner(world);
        save.hinted.insert("l1_01_hello".into());
        save.done.remove("l2_01_if_else");
        assert!(!earned(world, &save, Rule::NoHints(1)) && earned(world, &save, Rule::NoHints(3)));
        assert!(!earned(world, &save, Rule::Through(6)) && earned(world, &save, Rule::Boss(2)));
        assert!(!earned(world, &save, Rule::Everything));
    }
}
