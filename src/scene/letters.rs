use crate::ui::{Canvas, Ink};
use crate::{dice, world::Drawing};

const GRAVITY: f32 = 0.11;
const LATEST: u64 = 9;

pub struct Letters {
    letters: Vec<(char, i32, i32, usize)>,
    floor: i32,
}

impl Letters {
    pub fn of(drawing: &Drawing, (x, y): (i32, i32), floor: i32) -> Letters {
        let rows = drawing.iter().zip(y..);
        let signs = rows.flat_map(|(row, y)| row.chars().zip(x..).map(move |(sign, x)| (sign, x, y)));
        let letters = signs.filter(|(sign, ..)| *sign != ' ').map(|(sign, x, y)| {
            let wait = dice::hash(format!("{x} {y}").as_bytes()) % LATEST;
            (sign, x, y, wait as usize)
        });
        Letters { letters: letters.collect(), floor }
    }

    pub fn frames(&self) -> usize {
        LATEST as usize + (2.0 * self.floor as f32 / GRAVITY).sqrt().ceil() as usize
    }

    pub fn draw(&self, frame: usize, canvas: &mut Canvas, whole: impl Into<Ink>, loose: impl Into<Ink>) {
        let (whole, loose) = (whole.into(), loose.into());
        for (sign, x, y, wait) in &self.letters {
            let time = frame.saturating_sub(*wait) as f32;
            let place = (*y + (GRAVITY * time * time / 2.0) as i32).min(self.floor);
            canvas.write(*x, place, &sign.to_string(), if place > *y { loose } else { whole });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ansi::strip;
    use crate::ui::Role;

    #[test]
    fn letters_stay_and_then_lie_on_the_floor() {
        let letters = Letters::of(&vec!["ab".into(), "c".into()], (1, 0), 4);
        let seen = |frame: usize| -> Vec<String> {
            let mut canvas = Canvas::new(5, 5);
            letters.draw(frame, &mut canvas, Role::Foe, Role::Soft);
            canvas.lines().iter().map(|line| strip(line)).collect()
        };
        assert_eq!(seen(0)[..2], [" ab  ", " c   "]);
        let end = seen(letters.frames());
        assert!(end[..4].iter().all(|line| line.trim().is_empty()) && end[4].contains('b'), "{end:?}");
    }
}
