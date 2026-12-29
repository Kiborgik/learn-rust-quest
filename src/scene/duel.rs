use super::{between, ease};
use crate::ui::{Canvas, Film, Role, Size, visible};
use crate::world::{Drawing, width};

const WIDEST: usize = 48;
const SPRITE_ROWS: usize = 6;
pub const LUNGE: [i32; 7] = [1, 4, 8, 8, 8, 5, 2];
const SHAKE: [i32; 5] = [2, -2, 1, -1, 0];
const IMPACT: usize = 2;
const FLASH: usize = 4;
const POOF: usize = 8;
const DRAIN: usize = 14;
const WALK: usize = 12;
const BATTLE: usize = 60;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Meter {
    pub before: u32,
    pub left: u32,
    pub total: u32,
    pub label: String,
}

#[derive(Clone, Debug)]
pub struct Fighter {
    pub name: String,
    pub mini: String,
    pub drawing: Drawing,
    pub meter: Meter,
    pub role: Role,
}

#[derive(Clone, Debug)]
pub enum Blow {
    Calm,
    Arrives,
    Hit,
    Beaten { old: Box<Fighter>, poof: Drawing },
    Battle(Vec<bool>),
    Blocked,
    Ouch,
}

pub struct Duel {
    pub crab: Fighter,
    pub foe: Fighter,
    pub blow: Blow,
    pub shout: String,
    friend: String,
    width: usize,
    size: Size,
}

fn pace(rounds: &[bool]) -> usize {
    (BATTLE / rounds.len().max(1)).clamp(5, 8)
}

impl Meter {
    fn share(&self, value: f32) -> f32 {
        if self.total == 0 { 1.0 } else { (value / self.total as f32).clamp(0.0, 1.0) }
    }

    fn draw(&self, canvas: &mut Canvas, (x, y): (i32, i32), room: usize, part: f32, role: Role) {
        let bar = (room / 2).min(room.saturating_sub(visible(&self.label) + 1));
        let now = between(self.before as f32, self.left as f32, part);
        canvas.bar((x, y), bar, self.share(now), self.share(self.before as f32), role);
        canvas.write(x + bar as i32 + 1, y, &self.label, Role::Soft);
    }
}

impl Duel {
    pub fn new(crab: Fighter, foe: Fighter, blow: Blow, shout: &str, room: usize, size: Size) -> Duel {
        Duel { crab, foe, blow, shout: shout.to_string(), friend: String::new(), width: room.min(WIDEST), size }
    }

    pub fn with(self, friend: String) -> Duel {
        Duel { friend, ..self }
    }

    fn fighter(&self, canvas: &mut Canvas, who: &Fighter, x: i32, role: Role) {
        if self.size == Size::Big {
            let top = SPRITE_ROWS as i32 - who.drawing.len() as i32;
            canvas.sprite(x, top, &who.drawing, role);
        }
    }

    fn place(&self, who: &Fighter) -> i32 {
        let half = self.width / 2;
        let left = half + half.saturating_sub(width(&who.drawing)) / 2;
        left as i32
    }

    fn block_of(&self, foe: &Fighter) -> (i32, usize) {
        let half = self.width / 2;
        let needed = visible(&self.title(foe)).max(half);
        ((self.width - needed.min(self.width)) as i32, needed.min(self.width))
    }

    fn title(&self, who: &Fighter) -> String {
        match self.size {
            Size::Big => who.name.clone(),
            Size::Small => format!("{} {}", who.mini, who.name),
        }
    }

    fn lunge(&self, frame: usize) -> (i32, i32) {
        let step = LUNGE.get(frame).copied().unwrap_or(0);
        match &self.blow {
            Blow::Hit | Blow::Beaten { .. } => (step, 0),
            Blow::Blocked => (step / 2, 0),
            Blow::Ouch => (0, -step),
            Blow::Battle(rounds) => {
                let pace = pace(rounds);
                let strikes = frame % pace < pace.div_ceil(2);
                match rounds.get(frame / pace) {
                    Some(true) if strikes => (7, 1),
                    Some(false) if strikes => (-1, -7),
                    _ => (0, 0),
                }
            }
            Blow::Calm | Blow::Arrives => (0, 0),
        }
    }

    fn is_flash(&self, frame: usize) -> bool {
        match &self.blow {
            Blow::Calm | Blow::Arrives => false,
            Blow::Battle(_) => self.lunge(frame).0 > 0,
            _ => (IMPACT..IMPACT + FLASH).contains(&frame),
        }
    }

    fn left_part(&self, frame: usize) -> f32 {
        match &self.blow {
            Blow::Battle(rounds) => {
                let hits = |until: usize| rounds.iter().take(until).filter(|hit| **hit).count() as f32;
                hits(frame / pace(rounds) + 1) / hits(rounds.len()).max(1.0)
            }
            _ => ease(frame.saturating_sub(IMPACT), DRAIN),
        }
    }

    fn draw_foe(&self, frame: usize, canvas: &mut Canvas, step: i32) {
        let flash = |role| if self.is_flash(frame) { Role::Gold } else { role };
        let home = self.place(&self.foe);
        let walk = |since: usize| {
            let part = ease(frame.saturating_sub(since), WALK);
            between(self.width as f32, home as f32, part).round() as i32
        };
        match &self.blow {
            Blow::Beaten { old, .. } if frame < IMPACT + FLASH => {
                self.fighter(canvas, old, self.place(old), flash(old.role));
            }
            Blow::Beaten { poof, .. } if frame < IMPACT + FLASH + POOF => {
                let x = self.width / 2 + (self.width / 2).saturating_sub(width(poof)) / 2;
                canvas.sprite(x as i32, 1, poof, Role::Gold);
            }
            Blow::Beaten { .. } => self.fighter(canvas, &self.foe, walk(IMPACT + FLASH + POOF), self.foe.role),
            Blow::Arrives => self.fighter(canvas, &self.foe, walk(0), self.foe.role),
            Blow::Ouch => self.fighter(canvas, &self.foe, home + step, self.foe.role),
            Blow::Calm | Blow::Hit | Blow::Blocked | Blow::Battle(_) => {
                self.fighter(canvas, &self.foe, home + step, flash(self.foe.role));
            }
        }
    }
}

impl Film for Duel {
    fn size(&self) -> (usize, usize) {
        (self.width, if self.size == Size::Big { SPRITE_ROWS + 3 } else { 2 })
    }

    fn is_outside(&self, _: usize) -> bool {
        true
    }

    fn frames(&self) -> usize {
        match &self.blow {
            Blow::Calm => 1,
            Blow::Arrives => WALK + 2,
            Blow::Hit | Blow::Blocked | Blow::Ouch => IMPACT + DRAIN + 2,
            Blow::Battle(rounds) => pace(rounds) * rounds.len() + 3,
            Blow::Beaten { .. } => IMPACT + FLASH + POOF + WALK + 1,
        }
    }

    fn in_words(&self) -> String {
        format!("{}: {}", self.foe.name, self.foe.meter.label)
    }

    fn draw(&self, frame: usize, canvas: &mut Canvas) {
        let (mine, theirs) = self.lunge(frame);
        let is_hurt = match &self.blow {
            Blow::Battle(_) => theirs < 0,
            blow => matches!(blow, Blow::Ouch) && self.is_flash(frame),
        };
        self.fighter(canvas, &self.crab, 1 + mine, if is_hurt { Role::Bad } else { self.crab.role });
        if self.size == Size::Big {
            let x = (2 + width(&self.crab.drawing)) as i32 + mine / 2;
            canvas.write(x, SPRITE_ROWS as i32 - 1, &self.friend, Role::Good);
        }
        self.draw_foe(frame, canvas, theirs);
        let starts = if let Blow::Battle(rounds) = &self.blow { pace(rounds) * rounds.len() } else { IMPACT };
        if frame >= starts && !self.shout.is_empty() && self.size == Size::Big {
            let x = (self.width.saturating_sub(visible(&self.shout)) / 2) as i32;
            canvas.shout(x, 0, &self.shout, if matches!(self.blow, Blow::Ouch) { Role::Bad } else { Role::Gold });
        }
        let is_one_blow = !matches!(self.blow, Blow::Calm | Blow::Arrives | Blow::Battle(_));
        if is_one_blow && (IMPACT..IMPACT + SHAKE.len()).contains(&frame) {
            canvas.shake(SHAKE[frame - IMPACT]);
        }
        let row = self.size().1 as i32 - 2;
        let shown = match &self.blow {
            Blow::Beaten { old, .. } if frame < IMPACT + FLASH + POOF => old,
            _ => &self.foe,
        };
        let (x, room) = self.block_of(shown);
        let half = self.width - room;
        canvas.shout(1, row, &self.title(&self.crab), self.crab.role);
        canvas.shout(x, row, &self.title(shown), shown.role);
        let part = self.left_part(frame);
        self.crab.meter.draw(canvas, (1, row + 1), half.max(self.width / 2) - 2, 1.0, self.crab.role);
        self.foe.meter.draw(canvas, ((self.width / 2) as i32, row + 1), self.width / 2, part, Role::Bad);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ansi::strip;
    use crate::ui::{picture, still};
    use std::time::Duration;

    fn fighter(name: &str, sign: &str, left: u32) -> Fighter {
        let meter = Meter { before: 4, left, total: 4, label: format!("{left} left") };
        Fighter { name: name.into(), mini: "(o)".into(), drawing: vec![sign.repeat(5)], meter, role: Role::Foe }
    }

    fn duel(blow: Blow, size: Size) -> Duel {
        Duel::new(fighter("You", "a", 4), fighter("Foe", "b", 1), blow, "HIT!", 40, size)
    }

    fn seen(lines: &[String]) -> String {
        lines.iter().map(|line| strip(line) + "\n").collect()
    }

    #[test]
    fn every_blow_ends_with_both_fighters_at_home() {
        let old = Blow::Beaten { old: Box::new(fighter("Old", "c", 0)), poof: vec!["poof".into()] };
        let home = seen(&still(&duel(Blow::Calm, Size::Big))).replace("HIT!", "    ");
        for blow in [Blow::Arrives, Blow::Hit, old, Blow::Blocked, Blow::Ouch] {
            let end = seen(&still(&duel(blow.clone(), Size::Big)));
            for sign in ["aaaaa", "bbbbb"] {
                let place = |text: &str| text.lines().find_map(|line| line.find(sign));
                assert_eq!(place(&end), place(&home), "{blow:?}");
            }
        }
    }

    #[test]
    fn a_beaten_foe_leaves_and_the_next_one_comes() {
        let film = duel(Blow::Beaten { old: Box::new(fighter("Old", "c", 0)), poof: vec!["poof".into()] }, Size::Big);
        let shows = |frame: usize, sign: &str| seen(&picture(&film, frame)).contains(sign);
        assert!(shows(0, "ccccc") && !shows(0, "bbbbb"));
        assert!(!shows(film.frames() - 1, "ccccc"));
        for sign in ["ccccc", "poof"] {
            let count = (0..film.frames()).filter(|frame| shows(*frame, sign)).count();
            assert!(film.pause() * count as u32 >= Duration::from_millis(200), "{sign} stays {count} frames");
        }
    }

    #[test]
    fn every_test_is_a_blow_that_can_be_seen() {
        for count in 1..=12 {
            let rounds: Vec<bool> = (0..count).map(|round| round % 3 != 1).collect();
            let film = duel(Blow::Battle(rounds.clone()), Size::Big);
            let steps: Vec<(i32, i32)> = (0..film.frames()).map(|frame| film.lunge(frame)).collect();
            let blows: Vec<&[(i32, i32)]> = steps.chunk_by(|a, b| a == b).filter(|blow| blow[0] != (0, 0)).collect();
            assert_eq!(blows.iter().map(|blow| blow[0].0 > 0).collect::<Vec<_>>(), rounds);
            assert!(blows.iter().all(|blow| film.pause() * blow.len() as u32 >= Duration::from_millis(100)), "{count}");
            assert!(film.pause() * film.frames() as u32 <= Duration::from_secs(3), "{count}");
            let left: Vec<f32> = (0..film.frames()).map(|frame| film.left_part(frame)).collect();
            assert!(left.is_sorted() && left.last() == Some(&1.0), "{left:?}");
        }
    }

    #[test]
    fn the_small_scene_has_names_and_bars() {
        let small = still(&duel(Blow::Hit, Size::Small));
        let text = seen(&small);
        assert_eq!(small.len(), 2);
        assert!(["You", "Foe", "4 left", "1 left"].iter().all(|word| text.contains(word)), "{text}");
    }
}
