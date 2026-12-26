use crate::dice;
use crate::ui::{Canvas, Film, Role};
use crate::world::{Drawing, width};

const ROWS: usize = 12;
const APART: usize = 22;
const SPEED: usize = 1;
const NAMES: i32 = 9;
const COLORS: [Role; 6] = [Role::Foe, Role::Gold, Role::Link, Role::Good, Role::Bad, Role::Text];
const PAPER: usize = 26;

pub struct Parade {
    pub crab: Drawing,
    pub guests: Vec<(String, Drawing)>,
    pub room: usize,
}

impl Film for Parade {
    fn size(&self) -> (usize, usize) {
        (self.room, ROWS)
    }

    fn frames(&self) -> usize {
        (self.room + (self.guests.len() + 1) * APART) / SPEED
    }

    fn in_words(&self) -> String {
        self.guests.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>().join(", ")
    }

    fn draw(&self, frame: usize, canvas: &mut Canvas) {
        for paper in 0..PAPER {
            let luck = dice::hash(&[paper as u8, b'k']) as usize;
            let y = (frame / (2 + luck % 2) + luck / 7) % (ROWS - 2);
            canvas.write(
                (luck % self.room) as i32,
                y as i32,
                ["*", "+", ".", "'"][luck / 11 % 4],
                COLORS[paper % COLORS.len()],
            );
        }
        let start = self.room as i32 - (frame * SPEED) as i32;
        let steps = |place: usize| i32::from((frame / 3 + place).is_multiple_of(2));
        canvas.sprite(start, NAMES - self.crab.len() as i32 - steps(0), &self.crab, Role::You);
        canvas.shout(start + width(&self.crab) as i32 + 1, 1, "|>>>", Role::Gold);
        (2..NAMES).for_each(|y| canvas.write(start + width(&self.crab) as i32 + 1, y, "|", Role::Soft));
        for (place, (name, drawing)) in self.guests.iter().enumerate() {
            let x = start + ((place + 1) * APART) as i32 + 4;
            canvas.sprite(x, NAMES - drawing.len() as i32 - steps(place + 1), drawing, COLORS[place % COLORS.len()]);
            canvas.write(x + (width(drawing) as i32 - name.chars().count() as i32) / 2, NAMES, name, Role::Soft);
        }
        canvas.write(0, ROWS as i32 - 2, &"=".repeat(self.room), Role::Line);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ansi::strip;
    use crate::ui::picture;

    #[test]
    fn everybody_passes_by() {
        let guest = |name: &str| (name.to_string(), vec!["(o_o)".to_string()]);
        let film = Parade { crab: vec!["\\/oo\\/".into()], guests: vec![guest("Anna"), guest("Bert")], room: 50 };
        let seen = |name: &str| {
            (0..film.frames()).any(|frame| picture(&film, frame).iter().any(|line| strip(line).contains(name)))
        };
        assert!(seen("Anna") && seen("Bert"));
        assert!(
            !picture(&film, 0).iter().chain(&picture(&film, film.frames())).any(|line| strip(line).contains("Bert"))
        );
    }
}
