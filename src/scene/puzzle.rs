use super::{between, ease};
use crate::dice;
use crate::ui::{Canvas, Film, Role, visible};

const FLIGHT: usize = 14;
const LATEST: u64 = 12;

pub struct Puzzle {
    pub rows: Vec<Vec<(Role, String)>>,
}

impl Film for Puzzle {
    fn size(&self) -> (usize, usize) {
        let wide = |row: &Vec<(Role, String)>| row.iter().map(|(_, text)| visible(text)).sum();
        (self.rows.iter().map(wide).max().unwrap_or(0), self.rows.len())
    }

    fn frames(&self) -> usize {
        FLIGHT + LATEST as usize
    }

    fn in_words(&self) -> String {
        let text = |row: &Vec<(Role, String)>| row.iter().map(|(_, text)| text.as_str()).collect();
        self.rows.iter().map(text).collect::<Vec<String>>().join("\n")
    }

    fn draw(&self, frame: usize, canvas: &mut Canvas) {
        let (wide, high) = self.size();
        for (y, row) in self.rows.iter().enumerate() {
            let signs = row.iter().flat_map(|(role, text)| text.chars().map(move |sign| (*role, sign)));
            for (x, (role, sign)) in signs.enumerate().filter(|(_, (_, sign))| *sign != ' ') {
                let luck = dice::hash(format!("{x} {y}").as_bytes());
                let time = (frame + 1).saturating_sub((luck % LATEST) as usize);
                let (far_x, far_y) = (luck / 97 % wide as u64, luck / 9_973 % high as u64);
                let part = ease(time, FLIGHT);
                let place =
                    [(far_x, x), (far_y, y)].map(|(far, goal)| between(far as f32, goal as f32, part).round() as i32);
                if time > 0 {
                    canvas.write(place[0], place[1], &sign.to_string(), role);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ansi::strip;
    use crate::ui::{in_rows, picture};

    #[test]
    fn every_letter_finds_its_place() {
        let film = Puzzle { rows: in_rows("fn main() {\n    let a = 1;\n}", 40) };
        let seen = |frame: usize| -> Vec<String> {
            picture(&film, frame).iter().map(|line| strip(line).trim_end().to_string()).collect()
        };
        assert_eq!(seen(film.frames()).join("\n"), film.in_words());
        assert_ne!(seen(3).join("\n"), film.in_words());
    }
}
