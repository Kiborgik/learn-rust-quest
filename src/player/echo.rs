use super::Save;

const GAPS: &[u32] = &[1, 3, 7, 14, 30, 60];
const PER_SITTING: usize = 5;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Echo {
    pub level: u32,
    pub due: u32,
}

impl Echo {
    pub fn first(right: bool, today: u32) -> Echo {
        Echo::at(u32::from(right), today)
    }

    pub fn answered(self, right: bool, today: u32) -> Echo {
        Echo::at(if right { self.level + 1 } else { 0 }, today)
    }

    pub fn light(&self, today: u32) -> f32 {
        if self.due <= today { 0.1 } else { 0.35 + 0.65 * self.level as f32 / (GAPS.len() - 1) as f32 }
    }

    fn at(level: u32, today: u32) -> Echo {
        let level = level.min(GAPS.len() as u32 - 1);
        Echo { level, due: today + GAPS[level as usize] }
    }
}

impl Save {
    pub fn light(&self, id: &str, today: u32) -> Option<f32> {
        let known = self.done.contains(id);
        known.then(|| self.echoes.get(id).map_or(0.35, |echo| echo.light(today)))
    }

    pub fn due_echoes(&self, today: u32) -> Vec<String> {
        let mut due: Vec<(u32, &String)> =
            self.echoes.iter().filter(|(_, e)| e.due <= today).map(|(id, e)| (e.level, id)).collect();
        due.sort();
        due.into_iter().map(|(_, id)| id.clone()).take(PER_SITTING).collect()
    }

    pub fn adopt_quizzes(&mut self, today: u32) {
        for id in self.done.union(&self.quiz_done) {
            let missed = !self.quiz_right.contains(id);
            let level = u32::from(!missed);
            let due = if missed { today } else { today + GAPS[1] };
            self.echoes.entry(id.clone()).or_insert(Echo { level, due });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn right_answers_come_back_later_and_later() {
        let mut echo = Echo::first(true, 100);
        let mut gaps = Vec::new();
        for _ in 0..6 {
            let today = echo.due;
            echo = echo.answered(true, today);
            gaps.push(echo.due - today);
        }
        assert!(gaps.is_sorted());
        assert_eq!(gaps.last(), GAPS.last());
    }

    #[test]
    fn a_miss_comes_back_tomorrow() {
        let known = Echo { level: 4, due: 100 };
        assert_eq!(known.answered(false, 100), Echo { level: 0, due: 101 });
        assert_eq!(Echo::first(false, 7).due, 8);
    }

    #[test]
    fn weakest_echoes_come_first() {
        let mut save = Save::default();
        for (id, level, due) in [("a", 3, 5), ("b", 0, 9), ("c", 1, 10), ("d", 0, 11)] {
            save.echoes.insert(id.into(), Echo { level, due });
        }
        assert_eq!(save.due_echoes(10), ["b", "c", "a"]);
    }

    #[test]
    fn missed_and_unanswered_quizzes_come_back() {
        let mut save = Save::parse("done=l1_a\nanswered=l1_a\nanswered=l1_b\nquiz=l1_a\ndone=l1_c\n");
        save.adopt_quizzes(50);
        assert_eq!(save.due_echoes(50), ["l1_b", "l1_c"]);
        assert_eq!(save.echoes.len(), 3);
    }
}
