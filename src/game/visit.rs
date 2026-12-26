use crate::check::{self, Foe, Hp, Report};
use crate::files;
use crate::history::{Fix, Race};
use crate::ui::Stage;
use crate::view::Turn;
use crate::world::{Quest, World};
use std::time::{Instant, SystemTime};

pub struct Visit {
    pub quest: &'static Quest,
    pub hints: usize,
    pub before: Option<(Report, Hp)>,
    pub now: Option<(Report, Hp)>,
    pub stage: Option<Stage>,
    pub turn: Turn,
    pub known: Option<Fix>,
    pub is_first_meeting: bool,
    pub asked: Option<&'static str>,
    pub race: Option<Race>,
    pub since: Instant,
    pub started_broken: bool,
    pub helped: bool,
    foe: Foe,
    seen: Option<(SystemTime, usize)>,
}

impl Visit {
    pub fn new(world: &World, quest: &'static Quest) -> Visit {
        Visit {
            quest,
            hints: 0,
            before: None,
            now: None,
            stage: None,
            turn: Turn::First,
            known: None,
            is_first_meeting: false,
            asked: None,
            race: None,
            since: Instant::now(),
            started_broken: false,
            helped: false,
            foe: check::foe(quest, &files::pieces(world, quest).unwrap_or_default()),
            seen: files::newest_change(quest),
        }
    }

    pub fn has_changes(&self) -> bool {
        files::newest_change(self.quest) != self.seen
    }

    pub fn accept_changes(&mut self) -> bool {
        let changed = self.has_changes();
        self.seen = files::newest_change(self.quest);
        changed
    }

    pub fn learn(&mut self, report: Report) {
        if self.now.is_none() {
            self.started_broken = !report.passed();
        }
        self.foe.strongest = self.foe.strongest.max(report.error_count());
        let hp = match self.quest.fight() {
            Some(fight) => check::hp(&fight, &report, &self.foe),
            None => check::problems(&report, self.foe.strongest),
        };
        self.before = self.now.replace((report, hp));
    }

    pub fn report(&self) -> Option<&Report> {
        self.now.as_ref().map(|(report, _)| report)
    }

    pub fn is_won(&self) -> bool {
        self.report().is_some_and(Report::passed)
    }
}
