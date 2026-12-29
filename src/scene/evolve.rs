use crate::ui::{Canvas, Film, Role};
use crate::world::{Drawing, width};

const ROWS: usize = 7;
const BLINKS: &[usize] = &[0, 10, 18, 25, 31, 36, 40, 44];
const SPARKLE: usize = 18;
const SPARKS: [(i32, i32); 8] = [(-3, 1), (18, 0), (-2, 4), (19, 3), (1, 0), (15, 5), (-4, 6), (20, 6)];

pub struct Evolve {
    pub old: Drawing,
    pub new: Drawing,
    pub room: usize,
}

impl Evolve {
    fn blinks(&self) -> &'static [usize] {
        if self.old == self.new { &BLINKS[..1] } else { BLINKS }
    }
}

impl Film for Evolve {
    fn size(&self) -> (usize, usize) {
        (self.room, ROWS)
    }

    fn frames(&self) -> usize {
        self.blinks()[self.blinks().len() - 1] + SPARKLE
    }

    fn draw(&self, frame: usize, canvas: &mut Canvas) {
        let blinks = self.blinks();
        let changes = blinks.iter().filter(|blink| **blink <= frame).count();
        let is_done = changes == blinks.len();
        let drawing = if changes % 2 == 1 && !is_done { &self.old } else { &self.new };
        let role = if is_done || changes == 1 { Role::You } else { Role::Gold };
        let (x, y) = (6, (ROWS - drawing.len().min(ROWS)) as i32);
        if is_done {
            let sign = ["*", "+", "."][frame / 3 % 3];
            SPARKS.iter().for_each(|(dx, dy)| canvas.write(x + dx, *dy, sign, Role::Gold));
        }
        canvas.sprite(x + (17 - width(drawing).min(17)) as i32 / 2, y, drawing, role);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ansi::strip;
    use crate::ui::picture;
    use std::time::Duration;

    #[test]
    fn a_new_form_comes_in_steps_that_can_be_seen() {
        let film = Evolve { old: vec!["old".into()], new: vec!["new".into()], room: 48 };
        let is_new = |frame: usize| picture(&film, frame).iter().any(|line| strip(line).contains("new"));
        let forms: Vec<bool> = (0..film.frames()).map(is_new).collect();
        let steps: Vec<&[bool]> = forms.chunk_by(|a, b| a == b).collect();
        assert!(steps.len() > 3 && !forms[0] && forms.last() == Some(&true), "{forms:?}");
        assert!(steps.iter().all(|step| film.pause() * step.len() as u32 >= Duration::from_millis(150)), "{forms:?}");
        let same = Evolve { old: film.new.clone(), new: film.new.clone(), room: 48 };
        assert!(same.frames() < film.frames() / 2);
    }
}
