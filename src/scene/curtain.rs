use crate::ui::{Canvas, Film, Role, mix, visible};
use crate::world::{Drawing, width};

const LIGHT: f32 = 0.5;
const LETTERS: usize = 2;
const SWEEP: usize = 14;

pub struct Curtain {
    pub art: Drawing,
    pub title: String,
    pub room: usize,
}

impl Film for Curtain {
    fn size(&self) -> (usize, usize) {
        (self.room, self.art.len() + 2)
    }

    fn is_outside(&self, _: usize) -> bool {
        true
    }

    fn frames(&self) -> usize {
        self.art.len() + SWEEP + self.title.chars().count() / LETTERS + 1
    }

    fn draw(&self, frame: usize, canvas: &mut Canvas) {
        let left = (self.room.saturating_sub(width(&self.art)) / 2) as i32;
        let lit = frame.saturating_sub(self.art.len());
        let is_over = frame + 1 == self.frames();
        let sweep = lit as i32 * (self.room + self.art.len()) as i32 / SWEEP as i32;
        for (y, row) in self.art.iter().enumerate().take(frame + 1) {
            for (x, sign) in row.chars().enumerate().filter(|(_, sign)| *sign != ' ') {
                let distance = (x as i32 + y as i32 - sweep).abs();
                let glow = if lit > 0 && !is_over && distance < 5 { 1.0 - distance as f32 / 5.0 } else { 0.0 };
                let ink = if y == frame { Role::Gold.into() } else { mix(Role::Foe, Role::Text, LIGHT * glow * 2.0) };
                canvas.write(left + x as i32, y as i32, &sign.to_string(), ink);
            }
        }
        let shown: String = self.title.chars().take(lit * LETTERS).collect();
        let x = (self.room.saturating_sub(visible(&self.title)) / 2) as i32;
        canvas.shout(x, self.art.len() as i32 + 1, &shown, Role::Foe);
    }
}
