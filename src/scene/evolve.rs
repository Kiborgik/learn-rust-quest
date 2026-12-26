use crate::ui::{Canvas, Film, Role};
use crate::world::{Drawing, width};

const ROWS: usize = 7;
const BLINKS: &[usize] = &[0, 5, 9, 12, 14, 16, 17, 18, 19];
const SPARKS: [(i32, i32); 8] = [(-3, 1), (18, 0), (-2, 4), (19, 3), (1, 0), (15, 5), (-4, 6), (20, 6)];

pub struct Evolve {
    pub old: Drawing,
    pub new: Drawing,
    pub room: usize,
}

impl Film for Evolve {
    fn size(&self) -> (usize, usize) {
        (self.room, ROWS)
    }

    fn frames(&self) -> usize {
        BLINKS[BLINKS.len() - 1] + 10
    }

    fn draw(&self, frame: usize, canvas: &mut Canvas) {
        let changes = BLINKS.iter().filter(|blink| **blink <= frame).count();
        let is_done = frame > BLINKS[BLINKS.len() - 1];
        let drawing = if changes % 2 == 1 && !is_done { &self.old } else { &self.new };
        let role = if is_done || changes == 1 { Role::You } else { Role::Gold };
        let (x, y) = (6, (ROWS - drawing.len().min(ROWS)) as i32);
        if is_done {
            let sign = ["*", "+", "."][frame % 3];
            SPARKS.iter().for_each(|(dx, dy)| canvas.write(x + dx, *dy, sign, Role::Gold));
        }
        canvas.sprite(x + (17 - width(drawing).min(17)) as i32 / 2, y, drawing, role);
    }
}
