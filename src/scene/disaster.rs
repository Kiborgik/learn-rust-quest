use super::ease;
use super::letters::Letters;
use crate::dice;
use crate::ui::{Canvas, Film, Role};
use crate::world::Drawing;

const SHAKES: [i32; 6] = [2, -2, 2, -1, 1, 0];
const CRACKS: std::ops::Range<usize> = 1..9;
const BREAKS: usize = 8;
const ARMS: usize = 7;
const TICKS: usize = 14;
const FLOORS: usize = 22;

pub struct Crash {
    pub page: Drawing,
    pub words: String,
    pub is_short: bool,
    pub room: usize,
}

impl Crash {
    fn letters(&self) -> Letters {
        Letters::of(&self.page, (0, 0), self.page.len() as i32 - 1)
    }

    fn cracks(&self, length: usize, canvas: &mut Canvas) {
        let (x, y) = (self.room as f32 / 3.0, self.page.len() as f32 / 3.0);
        for arm in 0..ARMS {
            let mut angle = arm as f32 * std::f32::consts::TAU / ARMS as f32;
            let (mut x, mut y) = (x, y);
            for step in 0..length * 2 {
                let bend = dice::hash(&[arm as u8, step as u8]) % 5;
                angle += (bend as f32 - 2.0) / 6.0;
                let sign = match (angle.cos().abs() > 0.85, angle.sin() * angle.cos() > 0.0) {
                    (true, _) => "_",
                    (_, true) => "\\",
                    _ => "/",
                };
                canvas.shout(x as i32, y as i32, sign, Role::Bad);
                (x, y) = (x + 1.6 * angle.cos(), y + 0.8 * angle.sin());
            }
        }
    }
}

impl Film for Crash {
    fn size(&self) -> (usize, usize) {
        (self.room, self.page.len())
    }

    fn frames(&self) -> usize {
        if self.is_short { CRACKS.end + 1 } else { BREAKS + self.letters().frames() + 8 }
    }

    fn draw(&self, frame: usize, canvas: &mut Canvas) {
        let falls = if self.is_short { 0 } else { frame.saturating_sub(BREAKS) };
        self.letters().draw(falls, canvas, Role::Soft, Role::Line);
        if falls < 6 {
            self.cracks(frame.saturating_sub(CRACKS.start).min(CRACKS.len()), canvas);
        }
        canvas.shake(SHAKES.get(frame).copied().unwrap_or(0));
        if frame + 9 >= self.frames() {
            let x = self.room.saturating_sub(self.words.chars().count()) / 2;
            canvas.shout(x as i32, self.page.len() as i32 / 3, &self.words, Role::Bad);
        }
    }
}

pub struct RollOver {
    pub is_below_zero: bool,
    pub room: usize,
    pub rows: usize,
}

impl Film for RollOver {
    fn size(&self) -> (usize, usize) {
        (self.room, self.rows)
    }

    fn frames(&self) -> usize {
        TICKS + 14
    }

    fn draw(&self, frame: usize, canvas: &mut Canvas) {
        let left = TICKS.saturating_sub(frame);
        let number = if self.is_below_zero { left.min(3) } else { 255 - left.min(9) };
        let has_rolled = frame >= TICKS + 3;
        let shown = match (has_rolled, self.is_below_zero) {
            (true, true) => 255,
            (true, false) => 0,
            _ => number,
        };
        let x = self.room as i32 / 2 - 8;
        let role = if has_rolled { Role::Bad } else { Role::Gold };
        canvas.write(x, 1, ".---. .---. .---.", Role::Line);
        canvas.write(x, 3, "'---' '---' '---'", Role::Line);
        let spins = (TICKS..TICKS + 3).contains(&frame);
        for (i, digit) in format!("{shown:03}").chars().enumerate() {
            let digit = if spins { ['|', '/', '-'][frame % 3] } else { digit };
            canvas.write(x + 6 * i as i32, 2, "|   |", Role::Line);
            canvas.shout(x + 6 * i as i32 + 2, 2, &digit.to_string(), role);
        }
        let step = if self.is_below_zero { "- 1" } else { "+ 1" };
        canvas.shout(x + 20, 2, step, Role::You);
        if has_rolled {
            canvas.shake(SHAKES.get(frame - TICKS - 3).copied().unwrap_or(0));
            let words = "The number doesn't fit into its type.";
            canvas.write((self.room.saturating_sub(words.len()) / 2) as i32, 5, words, Role::Text);
        }
    }
}

pub struct Tower {
    pub name: String,
    pub room: usize,
    pub rows: usize,
}

impl Film for Tower {
    fn size(&self) -> (usize, usize) {
        (self.room, self.rows)
    }

    fn frames(&self) -> usize {
        FLOORS + 16
    }

    fn draw(&self, frame: usize, canvas: &mut Canvas) {
        let floors = frame.min(FLOORS);
        let tilt = ease(frame.saturating_sub(FLOORS), 14);
        let floor = format!("[ {}() ]", self.name);
        let x = 4 + floors as i32 / 6;
        for height in 0..floors {
            let sway = (tilt * tilt * height as f32 * 2.2) as i32;
            let drop = (tilt * height as f32 * 0.9) as i32;
            let y = self.rows as i32 - 1 - height as i32 + drop;
            let role = if height + 1 == floors { Role::Gold } else { Role::Foe };
            canvas.write(x + sway + (height % 2) as i32, y.min(self.rows as i32 - 1), &floor, role);
        }
        if frame > FLOORS + 6 {
            let words = "It calls itself again and again.";
            canvas.shout((self.room.saturating_sub(words.len()) / 2) as i32, 1, words, Role::Bad);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ansi::strip;
    use crate::ui::{picture, still};

    fn seen(lines: Vec<String>) -> String {
        lines.iter().map(|line| strip(line) + "\n").collect()
    }

    #[test]
    fn a_crash_breaks_the_page_and_says_why() {
        let page: Drawing = (0..12).map(|row| format!("line {row} of the page")).collect();
        let film = |is_short| Crash { page: page.clone(), words: "BOOM".into(), is_short, room: 60 };
        assert!(seen(picture(&film(false), 0)).contains("line 3 of the page"));
        let last = seen(still(&film(false)));
        assert!(last.contains("BOOM") && !last.contains("line 3 of the page"), "{last}");
        assert!(film(true).frames() < film(false).frames() / 2);
    }

    #[test]
    fn a_counter_rolls_over_in_both_directions() {
        let film = |is_below_zero| RollOver { is_below_zero, room: 48, rows: 9 };
        let digits = |lines: Vec<String>| -> String { lines[2].chars().collect::<String>() };
        let last = |is_below_zero| -> String {
            strip(&digits(still(&film(is_below_zero)))).chars().filter(char::is_ascii_digit).take(3).collect()
        };
        assert_eq!((last(false).as_str(), last(true).as_str()), ("000", "255"));
    }

    #[test]
    fn a_tower_grows_until_it_falls() {
        let film = Tower { name: "count".into(), room: 48, rows: 9 };
        let floors = |frame| seen(picture(&film, frame)).matches("count()").count();
        assert!(floors(2) < floors(8) && seen(still(&film)).contains("again"));
    }
}
