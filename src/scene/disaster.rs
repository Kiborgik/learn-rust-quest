use super::ease;
use super::letters::Letters;
use crate::dice;
use crate::ui::{Canvas, Film, Role};
use crate::world::Drawing;

const SHAKES: [i32; 6] = [2, -2, 2, -1, 1, 0];
const CRACKS: std::ops::Range<usize> = 1..9;
const BREAKS: usize = 8;
const ARMS: usize = 7;
const PER_NUMBER: usize = 8;
const TICKS: usize = 4 * PER_NUMBER;
const ROLLS: usize = TICKS + 6;
const TOO_BIG: &str = "The number doesn't fit into its type.";
const FLOORS: usize = 22;
const AGAIN: &str = "It calls itself again and again.";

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

    fn in_words(&self) -> String {
        self.words.clone()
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
        ROLLS + SHAKES.len() + 1
    }

    fn in_words(&self) -> String {
        TOO_BIG.to_string()
    }

    fn draw(&self, frame: usize, canvas: &mut Canvas) {
        let has_rolled = frame >= ROLLS;
        let left = 3_usize.saturating_sub(frame / PER_NUMBER);
        let shown = if has_rolled != self.is_below_zero { left } else { 255 - left };
        let x = self.room as i32 / 2 - 8;
        let role = if has_rolled { Role::Bad } else { Role::Gold };
        canvas.write(x, 1, ".---. .---. .---.", Role::Line);
        canvas.write(x, 3, "'---' '---' '---'", Role::Line);
        let spins = (TICKS..ROLLS).contains(&frame);
        for (i, digit) in format!("{shown:03}").chars().enumerate() {
            let digit = if spins { ['|', '/', '-'][frame / 2 % 3] } else { digit };
            canvas.write(x + 6 * i as i32, 2, "|   |", Role::Line);
            canvas.shout(x + 6 * i as i32 + 2, 2, &digit.to_string(), role);
        }
        let step = if self.is_below_zero { "- 1" } else { "+ 1" };
        canvas.shout(x + 20, 2, step, Role::You);
        if has_rolled {
            canvas.shake(SHAKES.get(frame - ROLLS).copied().unwrap_or(0));
            canvas.write((self.room.saturating_sub(TOO_BIG.len()) / 2) as i32, 5, TOO_BIG, Role::Text);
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

    fn in_words(&self) -> String {
        AGAIN.to_string()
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
            canvas.shout((self.room.saturating_sub(AGAIN.len()) / 2) as i32, 1, AGAIN, Role::Bad);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ansi::strip;
    use crate::ui::{picture, still};
    use std::time::Duration;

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
    fn every_number_of_the_counter_can_be_read() {
        for (is_below_zero, edge, rolled) in [(true, "000", "255"), (false, "255", "000")] {
            let film = RollOver { is_below_zero, room: 48, rows: 9 };
            let digits = |frame: usize| -> String {
                strip(&picture(&film, frame)[2]).chars().filter(char::is_ascii_digit).take(3).collect()
            };
            let shown: Vec<String> = (0..film.frames()).map(digits).collect();
            let numbers: Vec<&[String]> = shown.chunk_by(|a, b| a == b).filter(|same| same[0].len() == 3).collect();
            assert!(numbers.len() > 3, "{shown:?}");
            assert_eq!([&numbers[numbers.len() - 2][0], &numbers[numbers.len() - 1][0]], [edge, rolled]);
            for number in numbers {
                let time = film.pause() * number.len() as u32;
                assert!(time >= Duration::from_millis(200), "{} stays {time:?}", number[0]);
            }
        }
    }

    #[test]
    fn a_tower_grows_until_it_falls() {
        let film = Tower { name: "count".into(), room: 48, rows: 9 };
        let floors = |frame| seen(picture(&film, frame)).matches("count()").count();
        assert!(floors(2) < floors(8) && seen(still(&film)).contains("again"));
    }
}
