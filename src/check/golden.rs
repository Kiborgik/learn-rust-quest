use super::count;
use crate::files;
use crate::lex;
use crate::world::{Goal, Quest, World};
use std::fs;

pub struct Golden {
    pub is_reached: bool,
    pub own: usize,
    pub ours: usize,
}

fn reaches(goal: &Goal, code: &[String]) -> Option<bool> {
    match goal {
        Goal::Short => None,
        Goal::With(word) => Some(count(code, word) > 0),
        Goal::Without(word) => Some(count(code, word) == 0),
    }
}

pub fn golden(world: &World, quest: &Quest) -> Option<Golden> {
    let solved = files::solution(world, quest).ok()?;
    let read = |path: &str| fs::read_to_string(files::exercises().join(path)).ok();
    let own: Vec<String> = solved.iter().map(|file| read(&file.path)).collect::<Option<_>>()?;
    let size = |text: &String| lex::size(files::own_code(text));
    let (words, ours) = (own.iter().map(size).sum(), solved.iter().map(|file| size(&file.solved)).sum());
    let is_reached = reaches(&quest.brief.settings.golden, &own).unwrap_or(words <= ours);
    Some(Golden { is_reached, own: words, ours })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world;

    #[test]
    fn our_solutions_reach_every_golden_goal() {
        let world = world::open().unwrap();
        let is_wrong = |quest: &&Quest| {
            let goal = &quest.brief.settings.golden;
            let code = |shipped: bool| -> Vec<String> {
                let files = files::solution(world, quest).unwrap();
                files.into_iter().map(|file| if shipped { file.shipped } else { file.solved }).collect()
            };
            let is_there = matches!(goal, Goal::With(_)) && reaches(goal, &code(true)) == Some(true);
            is_there || reaches(goal, &code(false)) == Some(false)
        };
        let wrong: Vec<&str> = world.quests().filter(is_wrong).map(|quest| quest.id.as_str()).collect();
        assert!(wrong.is_empty(), "{wrong:?}");
    }

    #[test]
    fn our_solution_is_gold_and_a_longer_one_is_not() {
        files::empty_home();
        let world = world::small();
        files::sync(world).unwrap();
        let quest = world.quests().next().unwrap();
        files::solve(quest).unwrap();
        assert!(golden(world, quest).unwrap().is_reached);
        let path = files::exercises().join(&quest.open);
        let longer = fs::read_to_string(&path).unwrap().replacen("fn main() {", "fn main() {\n    let a = 1;", 1);
        fs::write(&path, longer).unwrap();
        assert!(!golden(world, quest).unwrap().is_reached);
    }
}
