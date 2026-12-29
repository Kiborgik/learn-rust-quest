use super::letters::Letters;
use super::{Meter, between, ease};
use crate::ui::{Canvas, Film, Role, Size, mix, visible};
use crate::world::{Drawing, width};

const SHAKE: [i32; 6] = [2, -2, 2, -1, 1, 0];
const FLASH: usize = 4;
const DRAIN: usize = 14;
const ROWS_PER_FRAME: usize = 1;
const LIGHT: f32 = 0.45;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    Calm,
    Comes,
    Hit,
    Strikes,
    Falls,
}

pub struct Boss {
    pub art: Drawing,
    pub name: String,
    pub meter: Meter,
    pub act: Act,
    pub shout: String,
    pub size: Size,
    pub room: usize,
}

impl Boss {
    fn rows(&self) -> usize {
        if self.size == Size::Big { self.art.len() } else { 0 }
    }

    fn margin(&self) -> i32 {
        (self.room.saturating_sub(width(&self.art)) / 2) as i32
    }

    fn part(&self, frame: usize) -> f32 {
        if self.act == Act::Hit { ease(frame.saturating_sub(FLASH), DRAIN) } else { 1.0 }
    }

    fn lost_rows(&self, frame: usize) -> usize {
        let now = between(self.meter.before as f32, self.meter.left as f32, self.part(frame));
        let lost = 1.0 - now / self.meter.total.max(1) as f32;
        (lost * self.art.len() as f32).round() as usize
    }

    fn draw_art(&self, frame: usize, canvas: &mut Canvas) {
        let is_flash = matches!(self.act, Act::Hit) && frame < FLASH;
        let shown = if self.act == Act::Comes { (frame + 1) * ROWS_PER_FRAME } else { self.art.len() };
        for (y, row) in self.art.iter().enumerate().take(shown) {
            let is_new = self.act == Act::Comes && y + 2 > frame * ROWS_PER_FRAME;
            for (x, sign) in row.chars().enumerate().filter(|(_, sign)| *sign != ' ') {
                let light = (x + 2 * y) as f32 / (width(&self.art) + 2 * self.art.len()) as f32;
                let ink = match () {
                    () if is_flash || is_new => Role::Gold.into(),
                    () if y < self.lost_rows(frame) => Role::Line.into(),
                    () => mix(Role::Foe, Role::Text, LIGHT * (1.0 - light)),
                };
                canvas.write(self.margin() + x as i32, y as i32, &sign.to_string(), ink);
            }
        }
    }
}

impl Film for Boss {
    fn size(&self) -> (usize, usize) {
        (self.room, self.rows() + 2)
    }

    fn is_outside(&self, _: usize) -> bool {
        true
    }

    fn frames(&self) -> usize {
        match self.act {
            Act::Calm => 1,
            Act::Comes => self.art.len() / ROWS_PER_FRAME + 4,
            Act::Hit => FLASH + DRAIN + 1,
            Act::Strikes => SHAKE.len() + 1,
            Act::Falls => Letters::of(&self.art, (0, 0), self.rows() as i32 - 1).frames() + 1,
        }
    }

    fn in_words(&self) -> String {
        format!("{}: {}", self.name, self.meter.label)
    }

    fn draw(&self, frame: usize, canvas: &mut Canvas) {
        if self.size == Size::Big {
            if self.act == Act::Falls {
                let letters = Letters::of(&self.art, (self.margin(), 0), self.rows() as i32 - 1);
                letters.draw(frame, canvas, Role::Foe, Role::Line);
            } else {
                self.draw_art(frame, canvas);
            }
        }
        if matches!(self.act, Act::Hit | Act::Strikes) {
            canvas.shake(SHAKE.get(frame).copied().unwrap_or(0));
        }
        let row = self.rows() as i32 + 1;
        let bar = self.room / 2;
        let share = |value: f32| (value / self.meter.total.max(1) as f32).clamp(0.0, 1.0);
        let now = between(self.meter.before as f32, self.meter.left as f32, self.part(frame));
        canvas.bar((1, row), bar, share(now), share(self.meter.before as f32), Role::Bad);
        canvas.write(bar as i32 + 2, row, &self.meter.label, Role::Soft);
        let right = self.room.saturating_sub(visible(&self.shout) + 1);
        let role = if self.act == Act::Strikes { Role::Bad } else { Role::Gold };
        if frame >= FLASH.min(self.frames() - 1) {
            canvas.shout(right as i32, row - 1, &self.shout, role);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ansi::strip;
    use crate::ui::{picture, still};

    fn boss(act: Act, before: u32, left: u32) -> Boss {
        let art = vec!["  ____".into(), " ( oo )".into(), "  '--'".into(), "  |  |".into()];
        let meter = Meter { before, left, total: 4, label: format!("{left}/4 heads") };
        Boss { art, name: "The Test".into(), meter, act, shout: String::new(), size: Size::Big, room: 40 }
    }

    #[test]
    fn the_picture_is_the_health_bar() {
        let lost: Vec<usize> = (0..=4).rev().map(|left| boss(Act::Calm, left, left).lost_rows(0)).collect();
        assert_eq!(lost, [0, 1, 2, 3, 4]);
        let hit = boss(Act::Hit, 4, 1);
        assert_eq!((hit.lost_rows(0), hit.lost_rows(hit.frames() - 1)), (0, 3));
    }

    #[test]
    fn a_boss_comes_line_by_line_and_falls_apart() {
        let signs = |lines: Vec<String>| {
            lines[..4]
                .iter()
                .flat_map(|line| strip(line).chars().collect::<Vec<_>>())
                .filter(|sign| *sign != ' ')
                .count()
        };
        let comes = boss(Act::Comes, 4, 4);
        let whole = signs(still(&boss(Act::Calm, 4, 4)));
        assert!(signs(picture(&comes, 0)) < whole);
        assert_eq!(signs(still(&comes)), whole);
        let end = still(&boss(Act::Falls, 0, 0));
        assert!(end[..3].iter().all(|line| strip(line).trim().is_empty()), "{end:?}");
    }
}
