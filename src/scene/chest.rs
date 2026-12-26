use super::{between, ease};
use crate::dice;
use crate::ui::{Canvas, Film, Role, visible};
use crate::world::{Drawing, width};

const ROWS: usize = 13;
const SHAKE: [i32; 4] = [0, 1, 0, -1];
const WAITS: usize = 5;
const OPENS: usize = 18;
const RISES: usize = 10;
const STAYS: usize = 14;
const SPARKS: u8 = 22;
const PULL: f32 = 0.055;

pub struct Treasure {
    pub closed: Drawing,
    pub open: Drawing,
    pub gift: Drawing,
    pub words: String,
    pub room: usize,
}

impl Treasure {
    fn sparks(&self, time: usize, canvas: &mut Canvas) {
        let (x, y) = (self.room as f32 / 2.0, (ROWS - self.open.len()) as f32);
        for spark in 0..SPARKS {
            let luck = dice::hash(&[spark, b'x']) % 100;
            let time = time as f32 - (luck % 7) as f32;
            if time < 0.0 {
                continue;
            }
            let (side, up) = ((luck as f32 - 50.0) / 32.0, 0.55 + (dice::hash(&[spark, b'y']) % 50) as f32 / 90.0);
            let place = (x + side * time, y - up * time + PULL * time * time);
            let (sign, role) = [("*", Role::Gold), ("·", Role::Gold), ("+", Role::You)][spark as usize % 3];
            if place.1 < (ROWS - 1) as f32 {
                canvas.write(place.0 as i32, place.1 as i32, sign, role);
            }
        }
    }
}

impl Film for Treasure {
    fn size(&self) -> (usize, usize) {
        (self.room, ROWS)
    }

    fn frames(&self) -> usize {
        OPENS + RISES + STAYS
    }

    fn in_words(&self) -> String {
        self.words.clone()
    }

    fn draw(&self, frame: usize, canvas: &mut Canvas) {
        let is_open = frame >= OPENS;
        let chest = if is_open { &self.open } else { &self.closed };
        let shakes = !is_open && frame > WAITS;
        let shift = if shakes { SHAKE[frame % 4] * (1 + (frame > OPENS - 5) as i32) } else { 0 };
        let x = (self.room - width(chest)) as i32 / 2 + shift;
        canvas.sprite(x, (ROWS - chest.len()) as i32, chest, if frame == OPENS { Role::Text } else { Role::Gold });
        if !is_open {
            return;
        }
        let time = frame - OPENS;
        self.sparks(time, canvas);
        let top = between((ROWS - chest.len()) as f32, 1.0, ease(time, RISES)) as i32;
        let centered = |length: usize| (self.room.saturating_sub(length) / 2) as i32;
        canvas.sprite(centered(width(&self.gift)), top, &self.gift, Role::You);
        if time >= RISES {
            canvas.shout(centered(visible(&self.words)), 2 + self.gift.len() as i32, &self.words, Role::Gold);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ansi::strip;
    use crate::ui::{picture, still};

    #[test]
    fn a_chest_keeps_its_secret_until_it_opens() {
        let film = Treasure {
            closed: vec![" ____ ".into(), "[_[]_]".into()],
            open: vec!["/____/".into(), "[____]".into()],
            gift: vec!["(hat)".into()],
            words: "a hat".into(),
            room: 40,
        };
        let seen = |lines: Vec<String>| lines.iter().map(|line| strip(line) + "\n").collect::<String>();
        assert!((0..OPENS).all(|frame| !seen(picture(&film, frame)).contains("hat")));
        assert!(seen(still(&film)).contains("(hat)") && seen(still(&film)).contains("a hat"));
    }
}
