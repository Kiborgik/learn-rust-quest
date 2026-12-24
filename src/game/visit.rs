use crate::check::{self, Foe, Hp, Report};
use crate::files;
use crate::world::{Quest, World};
use std::time::SystemTime;

pub struct Visit {
    pub quest: &'static Quest,
    pub hints: usize,
    pub hp: Option<Hp>,
    pub last: Option<Report>,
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
            hp: None,
            last: None,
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

    pub fn learn(&mut self, report: Report) -> Option<Report> {
        if self.last.is_none() {
            self.started_broken = !report.passed();
        }
        self.foe.strongest = self.foe.strongest.max(report.error_count());
        if let Some(fight) = self.quest.fight()
            && !report.passed()
        {
            self.hp = Some(check::hp(&fight, &report, &self.foe));
        }
        self.last.replace(report)
    }
}
