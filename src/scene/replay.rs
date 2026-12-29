use crate::diff::{Side, lines};
use crate::ui::{Canvas, Film, Role, cut};

const PER_TRY: usize = 40;
const GUTTER: usize = 6;

pub struct Take {
    pub title: String,
    pub code: String,
    pub role: Role,
}

pub struct Replay {
    pub takes: Vec<Take>,
    pub room: usize,
    pub rows: usize,
}

impl Film for Replay {
    fn size(&self) -> (usize, usize) {
        (self.room, self.rows)
    }

    fn frames(&self) -> usize {
        PER_TRY * self.takes.len().max(1)
    }

    fn draw(&self, frame: usize, canvas: &mut Canvas) {
        let number = (frame / PER_TRY).min(self.takes.len().saturating_sub(1));
        let Some(take) = self.takes.get(number) else { return };
        let before = number.checked_sub(1).map_or("", |last| &self.takes[last].code);
        let sides: Vec<(Side, &str)> =
            lines(before, &take.code).into_iter().filter(|(side, _)| *side != Side::Old).collect();
        let is_new = |side: Side| side == Side::New && number > 0;
        let first = sides.iter().position(|(side, _)| is_new(*side)).unwrap_or(0);
        let shown = self.rows.saturating_sub(2);
        let top = first.saturating_sub(shown / 3).min(sides.len().saturating_sub(shown));
        canvas.shout(1, 0, &take.title, take.role);
        for (row, (side, text)) in sides.iter().enumerate().skip(top).take(shown) {
            let y = (row - top + 2) as i32;
            let role = if is_new(*side) { Role::Good } else { Role::Soft };
            let sign = if is_new(*side) { "+" } else { " " };
            canvas.write(0, y, &format!("{:>3} {sign}", row + 1), if is_new(*side) { Role::Good } else { Role::Line });
            canvas.write(GUTTER as i32, y, &cut(text, self.room - GUTTER), role);
        }
        for (i, take) in self.takes.iter().enumerate().take(self.room / 2) {
            let sign = if i == number { "◉" } else { "·" };
            canvas.write((self.room - 2 * self.takes.len().min(self.room / 2) + 2 * i) as i32, 0, sign, take.role);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ansi::strip;
    use crate::ui::picture;
    use std::time::Duration;

    #[test]
    fn every_try_shows_what_was_new() {
        let take = |title: &str, code: &str| Take { title: title.into(), code: code.into(), role: Role::Bad };
        let film = Replay { takes: vec![take("one", "a\nb"), take("two", "a\nc\nb")], room: 40, rows: 6 };
        let seen = |frame: usize| picture(&film, frame).iter().map(|line| strip(line) + "\n").collect::<String>();
        assert!(seen(0).contains("one") && !seen(0).contains('+'));
        assert!(seen(PER_TRY).contains("two") && seen(PER_TRY).contains("2 + c"), "{}", seen(PER_TRY));
        assert!(film.pause() * PER_TRY as u32 >= Duration::from_millis(1_500));
    }
}
