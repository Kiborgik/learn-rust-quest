use super::{between, ease};
use crate::dice;
use crate::ui::{Canvas, Film, GLANCE, Role, cut};
use crate::world::{Drawing, width};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

const SKY: usize = 3;
const GUTTER: usize = 5;
const PER_LINE: usize = 2;
const LAST_STEPS: usize = 7;
const PATIENCE: Duration = Duration::from_millis(1500);
const CRAB: &str = "🦀";

#[derive(Clone, Debug, PartialEq)]
pub enum End {
    Error { line: usize, mini: String, code: String },
    Blocked { mini: String },
    Bites,
    Flag,
}

#[derive(Default)]
pub struct Clock {
    pub runs: AtomicBool,
    since: OnceLock<Instant>,
}

pub struct Run<'a> {
    pub code: Vec<String>,
    pub problems: usize,
    pub sun: Drawing,
    pub cloud: Drawing,
    pub clock: &'a Clock,
    pub limit: Duration,
    pub start: usize,
    pub end: Option<End>,
    pub room: usize,
    pub rows: usize,
}

impl Clock {
    fn running(&self) -> Duration {
        if !self.runs.load(Ordering::Relaxed) {
            return Duration::ZERO;
        }
        self.since.get_or_init(Instant::now).elapsed()
    }
}

impl Run<'_> {
    pub fn line_at(&self, frame: usize) -> usize {
        let last = self.code.len().saturating_sub(1);
        let goal = match &self.end {
            None => return (self.start + frame / PER_LINE).min(last),
            Some(End::Error { line, .. }) => line.saturating_sub(1).min(last),
            Some(_) => last,
        };
        let part = ease(frame, LAST_STEPS - 2);
        between(self.start.min(last) as f32, goal as f32, part).round() as usize
    }

    fn sky(&self, frame: usize, canvas: &mut Canvas) {
        if self.problems == 0 {
            canvas.sprite(2, 0, &self.sun, Role::Gold);
            return;
        }
        let clouds = match self.problems {
            0 | 1 => 1,
            2..=4 => 2,
            _ => 3,
        };
        let step = width(&self.cloud) + 3;
        for cloud in 0..clouds {
            canvas.sprite((1 + cloud * step) as i32, 0, &self.cloud, Role::Soft);
        }
        if self.problems > 1 {
            for drop in 0..clouds * 4 {
                let x = 2 + (drop * 7 + frame / 2 * 3) % (clouds * step);
                canvas.write(x as i32, 2, "'", Role::Link);
            }
        }
        if self.problems > 4 && dice::hash(&[(frame / 3) as u8]) % 5 == 0 {
            canvas.shout((step + 4) as i32, 2, "/_/", Role::Gold);
        }
    }

    fn snake(&self, canvas: &mut Canvas, part: f32) {
        let (right, bottom) = (self.room as i32 - 1, self.rows as i32 - 1);
        let ring = (0..=right).map(|x| (x, 0));
        let ring = ring.chain((1..=bottom).map(|y| (right, y))).chain((0..right).rev().map(|x| (x, bottom)));
        let ring: Vec<(i32, i32)> = ring.chain((1..bottom).rev().map(|y| (0, y))).collect();
        let length = (part.clamp(0.0, 1.0) * ring.len() as f32) as usize;
        for (i, (x, y)) in ring.iter().take(length).enumerate() {
            match i + 1 == length {
                true => canvas.shout(*x, *y, "O", Role::Foe),
                false => canvas.write(*x, *y, if i % 4 == 0 { "-" } else { "=" }, Role::Good),
            }
        }
    }
}

impl Film for Run<'_> {
    fn size(&self) -> (usize, usize) {
        (self.room, self.rows)
    }

    fn frames(&self) -> usize {
        LAST_STEPS + GLANCE
    }

    fn draw(&self, frame: usize, canvas: &mut Canvas) {
        self.sky(frame, canvas);
        let here = self.line_at(frame);
        let shown = self.rows.saturating_sub(SKY).max(1);
        let top = here.saturating_sub(shown / 2).min(self.code.len().saturating_sub(shown));
        for (row, line) in self.code.iter().enumerate().skip(top).take(shown) {
            let y = (SKY + row - top) as i32;
            let is_read = row <= here;
            canvas.write(0, y, &format!("{:>3}", row + 1), Role::Line);
            let text = cut(line, self.room - GUTTER);
            canvas.write(GUTTER as i32, y, &text, if is_read { Role::Text } else { Role::Line });
        }
        let y = (SKY + here - top) as i32;
        canvas.write(1, y, "  ", Role::Text);
        canvas.write(1, y, CRAB, Role::You);
        let is_there = frame + 2 >= LAST_STEPS;
        let right = |text: &str| self.room as i32 - text.chars().count() as i32 - 1;
        match &self.end {
            Some(End::Error { mini, code, .. }) if is_there => {
                let sign = format!(" {mini} {code}");
                canvas.shout(right(&sign), y, &sign, Role::Bad);
            }
            Some(End::Blocked { mini }) if is_there => canvas.shout(right(mini), y, &format!(" {mini}"), Role::Bad),
            Some(End::Flag) if is_there => {
                let flag = " |>>>";
                canvas.shout(right(flag), y, flag, Role::Good);
            }
            Some(End::Bites) => self.snake(canvas, 1.0),
            None if self.clock.running() > PATIENCE => {
                self.snake(canvas, self.clock.running().as_secs_f32() / self.limit.as_secs_f32());
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ansi::strip;
    use crate::ui::{picture, stays, still};

    fn run(clock: &Clock, end: Option<End>) -> Run<'_> {
        Run {
            code: (1..=20).map(|line| format!("code {line}")).collect(),
            problems: 2,
            sun: vec!["sun".into()],
            cloud: vec!["cloud".into()],
            clock,
            limit: Duration::from_secs(10),
            start: 0,
            end,
            room: 40,
            rows: 9,
        }
    }

    fn seen(lines: Vec<String>) -> String {
        lines.iter().map(|line| strip(line) + "\n").collect()
    }

    #[test]
    fn the_crab_stops_at_the_line_of_the_error() {
        let clock = Clock::default();
        let film = run(&clock, Some(End::Error { line: 12, mini: "(x)".into(), code: "E0308".into() }));
        let last = seen(still(&film));
        let place = last.lines().find(|line| line.contains(CRAB)).unwrap();
        assert!(place.contains("code 12") && place.contains("E0308"), "{last}");
    }

    #[test]
    fn without_a_result_the_crab_waits_at_the_last_line() {
        let clock = Clock::default();
        let film = run(&clock, None);
        assert_eq!((film.line_at(0), film.line_at(6), film.line_at(999)), (0, 3, 19));
        assert!(seen(picture(&film, 999)).contains("code 20"));
    }

    #[test]
    fn the_end_stays_until_it_is_seen() {
        let clock = Clock::default();
        let error = End::Error { line: 12, mini: "(x)".into(), code: "E0308".into() };
        for end in [error, End::Blocked { mini: "(x)".into() }, End::Flag, End::Bites] {
            let time = stays(&Run { problems: 1, ..run(&clock, Some(end.clone())) });
            assert!(time >= Duration::from_millis(500), "{end:?} stays {time:?}");
        }
    }

    #[test]
    fn a_snake_closes_its_ring_around_an_endless_loop() {
        let clock = Clock::default();
        let last = seen(still(&run(&clock, Some(End::Bites))));
        let lines: Vec<&str> = last.lines().collect();
        assert!(lines[0].starts_with('-') && lines[8].contains("==="), "{last}");
    }
}
