use super::{Echo, Save};
use crate::world::{Quest, Region};

pub const CARDS: usize = 3;
pub const OATH_TRIES: u32 = 5;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Oath {
    NoHint,
    FewTries,
}

const OATHS: &[(&str, Oath)] = &[("hint", Oath::NoHint), ("tries", Oath::FewTries)];

impl Save {
    pub fn has_packed(&self, boss: &Quest) -> bool {
        self.bag.split(' ').next() == Some(&boss.id)
    }

    pub fn pack(&mut self, boss: &Quest, cards: &[&Quest]) {
        let ids: Vec<&str> = [boss].iter().chain(cards).map(|quest| quest.id.as_str()).collect();
        self.bag = ids.join(" ");
    }

    pub fn cards<'w>(&self, region: &'w Region) -> Vec<&'w Quest> {
        let find = |id: &str| region.quests.iter().find(|quest| quest.id == id);
        self.bag.split(' ').skip(1).filter_map(find).collect()
    }

    pub fn weakest<'w>(&self, region: &'w Region) -> Vec<&'w Quest> {
        let memory = |quest: &&Quest| {
            (self.quiz_right.contains(&quest.id), self.echoes.get(&quest.id).map(|echo: &Echo| echo.level))
        };
        let mut quests: Vec<&Quest> = region.quests.iter().filter(|quest| !quest.boss).collect();
        quests.sort_by_key(memory);
        quests.truncate(CARDS);
        quests
    }

    pub fn swear(&mut self, oath: Oath, boss: &Quest) {
        let (name, _) = OATHS.iter().find(|(_, other)| *other == oath).expect("every oath has a name");
        self.oath = format!("{name} {}", boss.id);
    }

    pub fn oath_for(&self, boss: &Quest) -> Option<Oath> {
        let (name, id) = self.oath.split_once(' ')?;
        OATHS.iter().find(|(known, _)| *known == name && id == boss.id).map(|(_, oath)| *oath)
    }

    pub fn keeps_oath(&self, boss: &Quest) -> Option<bool> {
        self.oath_for(boss).map(|oath| match oath {
            Oath::NoHint => !self.hinted.contains(&boss.id),
            Oath::FewTries => self.tries.get(&boss.id).is_none_or(|tries| *tries <= OATH_TRIES),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world;

    #[test]
    fn a_bag_belongs_to_one_boss() {
        let region = world::open().unwrap().region(1).unwrap();
        let boss = region.boss().unwrap();
        let mut save = Save::default();
        assert!(!save.has_packed(boss) && save.weakest(region).len() == CARDS);
        save.pack(boss, &[&region.quests[2], &region.quests[4]]);
        let save = Save::parse(&save.text());
        assert!(save.has_packed(boss));
        assert_eq!(
            save.cards(region).iter().map(|quest| &quest.id).collect::<Vec<_>>(),
            [&region.quests[2].id, &region.quests[4].id]
        );
    }

    #[test]
    fn an_oath_can_break() {
        let region = world::open().unwrap().region(1).unwrap();
        let boss = region.boss().unwrap();
        let mut save = Save::default();
        assert_eq!(save.keeps_oath(boss), None);
        save.swear(Oath::FewTries, boss);
        save.tries.insert(boss.id.clone(), OATH_TRIES);
        assert_eq!((save.keeps_oath(boss), save.keeps_oath(&region.quests[0])), (Some(true), None));
        save.tries.insert(boss.id.clone(), OATH_TRIES + 1);
        assert_eq!(save.keeps_oath(boss), Some(false));
    }
}
