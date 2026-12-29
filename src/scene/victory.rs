use super::duel::LUNGE;
use super::ease;
use crate::dice;
use crate::ui::{Canvas, Film, Role, Size, visible};
use crate::world::{Drawing, width};

const SKY: usize = 7;
const JUMP: [i32; 8] = [0, 1, 1, 0, 0, 1, 1, 0];
const FLASH: std::ops::Range<usize> = 2..6;
const POOF: std::ops::Range<usize> = 6..14;
const PARTY: usize = 14;
const LETTERS: usize = 2;
const CONFETTI: usize = 22;
const COLORS: [Role; 4] = [Role::Gold, Role::You, Role::Link, Role::Good];

pub struct Victory {
    pub crab: [Drawing; 2],
    pub foe: Drawing,
    pub poof: Drawing,
    pub banner: String,
    pub climb: Vec<(u32, f32)>,
    pub size: Size,
    pub room: usize,
}

impl Victory {
    fn top(&self) -> usize {
        if self.size == Size::Big { SKY + 1 } else { 0 }
    }

    fn draw_party(&self, frame: usize, canvas: &mut Canvas) {
        let time = frame.saturating_sub(PARTY);
        let pose = if frame >= PARTY { time / 2 % 2 } else { 0 };
        let jump = if frame >= PARTY { JUMP.get(time).copied().unwrap_or(0) } else { 0 };
        let lunge = if self.foe.is_empty() { 0 } else { LUNGE.get(frame).copied().unwrap_or(0) };
        let crab = &self.crab[if frame + 1 >= self.frames() { 0 } else { pose }];
        let place = |drawing: &Drawing| (self.room / 2 + (self.room / 2).saturating_sub(width(drawing)) / 2) as i32;
        let ground = |drawing: &Drawing| (SKY - drawing.len().min(SKY)) as i32;
        if frame < POOF.start {
            let role = if FLASH.contains(&frame) { Role::Gold } else { Role::Foe };
            canvas.sprite(place(&self.foe), ground(&self.foe), &self.foe, role);
        } else if !self.foe.is_empty() {
            let role = if POOF.contains(&frame) { Role::Gold } else { Role::Line };
            canvas.sprite(place(&self.poof), 2, &self.poof, role);
        }
        if frame >= PARTY {
            self.confetti(time, canvas);
        }
        canvas.sprite(1 + lunge, ground(crab) - jump, crab, Role::You);
    }

    fn confetti(&self, time: usize, canvas: &mut Canvas) {
        for piece in 0..CONFETTI {
            let seed = dice::hash(format!("{piece} confetti").as_bytes()) as usize;
            let (wait, speed) = (seed % 9, 2 + seed / 9 % 2);
            let y = time.saturating_sub(wait) / speed;
            if time >= wait && y < SKY {
                let x = (piece * self.room + seed / 18 % self.room) / CONFETTI;
                let sign = ["*", "+", ".", "'"][seed / 7 % 4];
                canvas.write(x as i32, y as i32, sign, COLORS[piece % COLORS.len()]);
            }
        }
    }
}

impl Film for Victory {
    fn size(&self) -> (usize, usize) {
        (self.room, self.top() + 3)
    }

    fn frames(&self) -> usize {
        PARTY + (self.banner.chars().count() / LETTERS).max(self.climb.len()).max(JUMP.len()) + 1
    }

    fn in_words(&self) -> String {
        format!("{} {} XP", self.banner, self.climb.last().map_or(0, |(xp, _)| *xp))
    }

    fn draw(&self, frame: usize, canvas: &mut Canvas) {
        if self.size == Size::Big {
            self.draw_party(frame, canvas);
        }
        let lit = frame.saturating_sub(PARTY) * LETTERS;
        let row = self.top() as i32;
        let left = (self.room.saturating_sub(visible(&self.banner)) / 2) as i32;
        for (i, sign) in self.banner.chars().enumerate() {
            canvas.shout(left + i as i32, row, &sign.to_string(), if i < lit { Role::Good } else { Role::Line });
        }
        let step = frame.saturating_sub(PARTY).min(self.climb.len().saturating_sub(1));
        if let Some((xp, share)) = self.climb.get(step) {
            let bar = self.room / 2;
            canvas.bar((1, row + 2), bar, *share, 0.0, Role::You);
            canvas.shout(bar as i32 + 2, row + 2, &format!("{xp} XP"), Role::Gold);
        }
    }
}

pub fn climb(from: u32, to: u32, frames: usize, share: impl Fn(u32) -> f32) -> Vec<(u32, f32)> {
    let xp = |frame: usize| from + ((to - from) as f32 * ease(frame, frames - 1)).round() as u32;
    (0..frames).map(|frame| (xp(frame), share(xp(frame)))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ansi::strip;
    use crate::ui::{picture, still};
    use std::time::Duration;

    #[test]
    fn a_win_ends_with_the_whole_banner_and_all_xp() {
        let film = Victory {
            crab: [vec!["(crab)".into()], vec!["(CRAB)".into()]],
            foe: vec!["monster".into()],
            poof: vec!["poof".into()],
            banner: "WELL DONE".into(),
            climb: climb(10, 110, 12, |xp| xp as f32 / 200.0),
            size: Size::Big,
            room: 48,
        };
        let seen = |lines: Vec<String>| lines.iter().map(|line| strip(line) + "\n").collect::<String>();
        let (first, last) = (seen(picture(&film, 0)), seen(still(&film)));
        assert!(first.contains("monster") && !last.contains("monster"));
        let count = (0..film.frames()).filter(|frame| seen(picture(&film, *frame)).contains("monster")).count();
        assert!(film.pause() * count as u32 >= Duration::from_millis(200), "{count} frames");
        assert!(["(crab)", "WELL DONE", "110 XP"].iter().all(|word| last.contains(word)), "{last}");
    }

    #[test]
    fn xp_climbs_without_a_step_back() {
        let steps = climb(5, 400, 10, |_| 0.0);
        assert!(steps.is_sorted_by(|a, b| a.0 <= b.0));
        assert_eq!((steps[0].0, steps[9].0), (5, 400));
    }
}
