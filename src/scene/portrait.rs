use crate::dice;
use crate::ui::{Canvas, Film, Role};
use crate::world::{Drawing, width};

const ROWS: usize = 11;
const LENGTH: usize = 120;
const BLINK: usize = 3;
const GAP: i32 = 5;

pub struct Portrait {
    pub awake: Drawing,
    pub blinking: Drawing,
    pub friend: String,
    pub flames: Vec<Drawing>,
    pub room: usize,
}

impl Film for Portrait {
    fn size(&self) -> (usize, usize) {
        (self.room, ROWS)
    }

    fn is_outside(&self, _: usize) -> bool {
        true
    }

    fn frames(&self) -> usize {
        LENGTH
    }

    fn draw(&self, frame: usize, canvas: &mut Canvas) {
        let ground = ROWS as i32 - 1;
        let blinks = dice::hash(&[(frame / BLINK) as u8, b'e']).is_multiple_of(9) && frame + 1 < LENGTH;
        let crab = if blinks { &self.blinking } else { &self.awake };
        let breath = i32::from(frame / 14 % 2 == 1 && frame + 1 < LENGTH);
        canvas.sprite(2, ground - crab.len() as i32 - breath, crab, Role::You);
        canvas.write(0, ground, &"-".repeat(self.room), Role::Line);
        let x = 2 + width(crab) as i32 + 1;
        canvas.write(x, ground - 1, &self.friend, Role::Good);
        if let Some(flame) = self.flames.get(frame / 5 % self.flames.len().max(1)) {
            let x = (self.room as i32 - width(flame) as i32 - GAP).max(x);
            for (row, line) in flame.iter().enumerate() {
                let role = if row * 2 < flame.len() { Role::Gold } else { Role::You };
                canvas.sprite(x, ground - (flame.len() - row) as i32, std::slice::from_ref(line), role);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ansi::strip;
    use crate::ui::picture;

    #[test]
    fn a_portrait_moves_but_stays_the_same_crab() {
        let drawing = |eyes: &str| vec![format!("({eyes})")];
        let film = Portrait {
            awake: drawing("oo"),
            blinking: drawing("--"),
            friend: "(^v^)".into(),
            flames: vec![vec!["~*~".into()]],
            room: 48,
        };
        let seen = |frame: usize| picture(&film, frame).iter().map(|line| strip(line) + "\n").collect::<String>();
        assert!((0..LENGTH).any(|frame| seen(frame).contains("(--)")));
        assert!(seen(LENGTH - 1).contains("(oo)") && seen(LENGTH - 1).contains("~*~") && seen(0).contains("(^v^)"));
    }
}
