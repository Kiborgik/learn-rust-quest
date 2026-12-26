use crate::dice;
use crate::ui::{Canvas, Film, Role};
use crate::world::{Drawing, width};

const CELL: usize = 22;
const FIGURE: usize = 17;
const HIGH: usize = 9;
const DUST: u8 = 9;
const FALL: usize = 90;
const LIGHTS: [(f32, &str, Role); 4] =
    [(0.8, "✦", Role::Gold), (0.55, "*", Role::Text), (0.3, "+", Role::Soft), (0.0, ".", Role::Bad)];

pub struct Figure {
    pub name: String,
    pub drawing: Drawing,
    pub stars: Vec<Option<f32>>,
}

pub struct Sky {
    pub figures: Vec<Figure>,
    pub room: usize,
}

impl Sky {
    fn per_row(&self) -> usize {
        (self.room / CELL).clamp(1, self.figures.len().max(1))
    }

    fn figure(&self, figure: &Figure, (left, top): (i32, i32), frame: usize, canvas: &mut Canvas) {
        let known = figure.stars.iter().flatten().count();
        let is_whole = known == figure.stars.len();
        let x = left + (FIGURE.saturating_sub(width(&figure.drawing)) / 2) as i32;
        for (row, line) in figure.drawing.iter().enumerate() {
            for (column, sign) in line.chars().enumerate().filter(|(_, sign)| *sign != ' ') {
                let place = (x + column as i32, top + row as i32);
                let Some(star) = sign.to_digit(10).map(|digit| (digit as usize + 9) % 10) else {
                    if known > 0 {
                        canvas.write(
                            place.0,
                            place.1,
                            &sign.to_string(),
                            if is_whole { Role::Link } else { Role::Line },
                        );
                    }
                    continue;
                };
                let twinkles = dice::hash(&[star as u8, column as u8, (frame / 12) as u8]).is_multiple_of(5);
                match figure.stars.get(star).copied().flatten() {
                    None => canvas.write(place.0, place.1, "·", Role::Line),
                    Some(light) => {
                        let (_, sign, role) = LIGHTS.iter().find(|(least, ..)| light >= *least).unwrap_or(&LIGHTS[3]);
                        canvas.shout(place.0, place.1, sign, if twinkles && light >= 0.3 { Role::Text } else { *role });
                    }
                }
            }
        }
        let name = if known > 0 { figure.name.as_str() } else { "?" };
        let middle = left + (FIGURE.saturating_sub(name.chars().count()) / 2) as i32;
        canvas.write(middle, top + HIGH as i32 - 2, name, if is_whole { Role::Text } else { Role::Soft });
    }
}

impl Film for Sky {
    fn size(&self) -> (usize, usize) {
        (self.room, self.figures.len().div_ceil(self.per_row()) * HIGH)
    }

    fn frames(&self) -> usize {
        1
    }

    fn draw(&self, frame: usize, canvas: &mut Canvas) {
        let (room, high) = self.size();
        for dust in 0..DUST * self.figures.len() as u8 {
            let luck = dice::hash(&[dust, b'd']);
            canvas.write((luck % room as u64) as i32, (luck / 331 % high as u64) as i32, ".", Role::Line);
        }
        let (time, start) = (frame % FALL, dice::hash(&[(frame / FALL) as u8]) as usize % room);
        for tail in 0..4 {
            let x = (start + room / 2 + tail) as i32 - 2 * time as i32;
            canvas.write(x, time as i32 / 2 - tail as i32 / 2, if tail == 0 { "*" } else { "-" }, Role::Soft);
        }
        for (place, figure) in self.figures.iter().enumerate() {
            let (row, column) = (place / self.per_row(), place % self.per_row());
            let corner = ((column * (room / self.per_row()) + 1) as i32, (row * HIGH) as i32);
            self.figure(figure, corner, frame, canvas);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ansi::strip;
    use crate::ui::picture;

    #[test]
    fn a_star_shines_as_bright_as_you_remember() {
        let figure = |stars: Vec<Option<f32>>| Figure { name: "Fox".into(), drawing: vec!["1--2--3".into()], stars };
        let seen = |stars: Vec<Option<f32>>| -> String {
            let film = Sky { figures: vec![figure(stars)], room: 22 };
            strip(&picture(&film, 60)[0])
        };
        assert!(seen(vec![Some(1.0), Some(0.4), Some(0.1)]).contains("✦--+--."));
        assert!(seen(vec![None, None, None]).contains("·  ·  ·"));
    }
}
