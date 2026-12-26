pub const QUIZ_XP: u32 = 30;
pub const ECHO_XP: u32 = 10;
pub const SECOND_CHANCE_XP: u32 = 20;
pub const SEAL_XP: u32 = 5;
pub const DRILL_XP: u32 = 10;
pub const NEMESIS_XP: u32 = 25;
pub const GOLDEN_XP: u32 = 15;
pub const FIRST_TRY_XP: u32 = 20;
pub const HINT_PATIENCE: u32 = 3;
pub const MOST_TORCHES: u32 = 2;
const COMBO_STEP_XP: u32 = 5;
const COMBO_MOST_XP: u32 = 25;
const DAILY_XP: u32 = 20;
const DAILY_STREAK_XP: u32 = 5;
const DAILY_MOST_XP: u32 = 50;

pub struct Rank {
    pub xp: u32,
    pub name: &'static str,
}

const fn rank(xp: u32, name: &'static str) -> Rank {
    Rank { xp, name }
}

pub const RANKS: &[Rank] = &[
    rank(0, "Crab Hatchling"),
    rank(200, "Tiny Crab"),
    rank(450, "Shell Apprentice"),
    rank(800, "Loop Master"),
    rank(1_300, "Borrow Squire"),
    rank(2_000, "Ferris Knight"),
    rank(3_200, "Guild Crab"),
    rank(5_000, "Pattern Ranger"),
    rank(7_000, "Bazaar Trader"),
    rank(9_000, "Error Tamer"),
    rank(11_000, "Trait Mage"),
    rank(13_000, "Iterator Sage"),
    rank(15_000, "Bug Hunter"),
    rank(17_000, "Maze Runner"),
    rank(19_000, "Lifetime Lord"),
    rank(21_000, "Clock Maker"),
    rank(23_000, "Beekeeper"),
    rank(26_000, "Crate Smith"),
    rank(29_500, "Data Alchemist"),
    rank(33_000, "Command Master"),
    rank(37_000, "Thread Weaver"),
    rank(41_000, "Async Traveler"),
    rank(45_000, "Log Reader"),
    rank(49_000, "Web Builder"),
    rank(53_000, "Guild Founder"),
    rank(56_000, "Rustacean Legend"),
];

pub fn rank_index(xp: u32) -> usize {
    RANKS.iter().rposition(|r| xp >= r.xp).unwrap_or(0)
}

pub fn combo_xp(combo: u32) -> u32 {
    (combo.saturating_sub(1) * COMBO_STEP_XP).min(COMBO_MOST_XP)
}

pub fn daily_xp(streak: u32) -> u32 {
    (DAILY_XP + DAILY_STREAK_XP * streak.saturating_sub(1)).min(DAILY_MOST_XP)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world;

    #[test]
    fn ranks_go_up() {
        assert!(RANKS.is_sorted_by(|a, b| a.xp < b.xp));
        assert_eq!(rank_index(0), 0);
        assert_eq!(rank_index(u32::MAX), RANKS.len() - 1);
    }

    #[test]
    fn the_top_rank_is_near_the_end_and_within_reach() {
        let possible: u32 = world::open().unwrap().quests().map(|quest| quest.xp + QUIZ_XP).sum();
        let top = RANKS[RANKS.len() - 1].xp;
        assert!((possible * 9 / 10..=possible).contains(&top), "top rank {top}, possible {possible}");
    }

    #[test]
    fn bonuses_are_capped() {
        assert_eq!((combo_xp(1), combo_xp(3), combo_xp(100)), (0, 10, COMBO_MOST_XP));
        assert_eq!((daily_xp(1), daily_xp(100)), (DAILY_XP, DAILY_MOST_XP));
    }
}
