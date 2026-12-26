use super::plain;
use super::skin::{Ink, RESET, Role, cell};
use super::text::width_of;
use crate::dice;

const FLAKES: usize = 18;
const UPPER: char = '▀';
const LOWER: char = '▄';
const EIGHTHS: [char; 8] = ['▏', '▎', '▍', '▌', '▋', '▊', '▉', '█'];
const TRAIL: char = '▓';
const EMPTY: char = '░';
const COVERED: char = '\0';

#[derive(Clone, Copy, PartialEq)]
struct Cell {
    sign: char,
    front: Ink,
    back: Option<Ink>,
    bold: bool,
}

const BLANK: Cell = Cell { sign: ' ', front: Ink::Role(Role::Text), back: None, bold: false };

#[derive(Clone)]
pub struct Canvas {
    width: usize,
    cells: Vec<Cell>,
}

impl Canvas {
    pub fn new(width: usize, height: usize) -> Canvas {
        Canvas { width, cells: vec![BLANK; width * height] }
    }

    fn at(&mut self, x: i32, y: i32) -> Option<&mut Cell> {
        let (x, y) = (usize::try_from(x).ok()?, usize::try_from(y).ok()?);
        if x < self.width { self.cells.get_mut(y * self.width + x) } else { None }
    }

    fn draw(&mut self, x: i32, y: i32, text: &str, front: Ink, bold: bool, see_through: bool) {
        let mut x = x;
        for sign in text.chars() {
            let width = width_of(sign) as i32;
            for (i, sign) in [sign, COVERED].into_iter().take(width as usize).enumerate() {
                if let Some(cell) = self.at(x + i as i32, y).filter(|_| !(see_through && sign == ' ')) {
                    *cell = Cell { sign, front, bold, ..*cell };
                }
            }
            x += width;
        }
    }

    pub fn write(&mut self, x: i32, y: i32, text: &str, ink: impl Into<Ink>) {
        self.draw(x, y, text, ink.into(), false, false);
    }

    pub fn shout(&mut self, x: i32, y: i32, text: &str, ink: impl Into<Ink>) {
        self.draw(x, y, text, ink.into(), true, false);
    }

    pub fn bar(&mut self, (x, y): (i32, i32), width: usize, now: f32, trail: f32, role: Role) {
        let eighths = |share: f32| (share * width as f32 * 8.0).round() as usize;
        let (now, trail) = (eighths(now), eighths(trail.max(now)));
        for place in 0..width {
            let full = (now.saturating_sub(place * 8)).min(8);
            let (sign, role) = match full {
                0 if trail > place * 8 => (TRAIL, Role::Gold),
                0 => (EMPTY, Role::Line),
                _ => (EIGHTHS[full - 1], role),
            };
            self.write(x + place as i32, y, &sign.to_string(), role);
        }
    }

    pub fn sprite(&mut self, x: i32, y: i32, rows: &[String], ink: impl Into<Ink>) {
        let ink = ink.into();
        for (row, y) in rows.iter().zip(y..) {
            self.draw(x, y, row, ink, true, true);
        }
    }

    pub fn hole(&mut self, x: i32, y: i32, width: usize) {
        for step in 0..width as i32 {
            if let Some(cell) = self.at(x + step, y) {
                *cell = BLANK;
            }
        }
    }

    pub fn fall(&mut self, falls: &str, frame: usize) {
        let signs: Vec<char> = falls.chars().collect();
        let high = self.cells.len() / self.width.max(1);
        for flake in 0..FLAKES.min(self.width * signs.len()) {
            let luck = dice::hash(&[flake as u8, b'w']) as usize;
            let y = (frame / (4 + luck % 3) + luck / 97) % high;
            let x = (luck / 7 + frame / 11 * (luck % 2)) % self.width;
            let is_free = |x: usize| {
                self.cells.get(y * self.width + x).is_some_and(|cell| cell.sign == ' ' && cell.back.is_none())
            };
            if !(x.saturating_sub(1)..=(x + 1).min(self.width - 1)).all(is_free) {
                continue;
            }
            if let Some(cell) = self.at(x as i32, y as i32) {
                *cell = Cell { sign: signs[luck / 13 % signs.len()], front: Role::Soft.into(), ..BLANK };
            }
        }
    }

    pub fn pixel(&mut self, x: i32, y: i32, color: impl Into<Ink>) {
        let is_top = y.rem_euclid(2) == 0;
        let Some(cell) = self.at(x, y.div_euclid(2)) else { return };
        let (top, bottom) = match cell.sign {
            UPPER => (Some(cell.front), cell.back),
            LOWER => (None, Some(cell.front)),
            _ => (None, None),
        };
        let color = Some(color.into());
        *cell = match if is_top { (color, bottom) } else { (top, color) } {
            (Some(front), back) => Cell { sign: UPPER, front, back, ..BLANK },
            (None, front) => Cell { sign: LOWER, front: front.unwrap_or(BLANK.front), ..BLANK },
        };
    }

    pub fn shake(&mut self, by: i32) {
        let old = self.clone();
        for (place, cell) in self.cells.iter_mut().enumerate() {
            let (x, y) = ((place % old.width) as i32 - by, place / old.width);
            let from = usize::try_from(x).ok().filter(|x| *x < old.width);
            *cell = from.map_or(BLANK, |x| old.cells[y * old.width + x]);
        }
    }

    pub fn lines(&self) -> Vec<String> {
        self.cells.chunks(self.width.max(1)).enumerate().map(|(y, row)| line(row, y)).collect()
    }
}

fn line(row: &[Cell], y: usize) -> String {
    let mut text = String::new();
    let mut last = String::new();
    for (x, cell) in row.iter().enumerate().filter(|(_, cell)| cell.sign != COVERED) {
        let code = if plain() || *cell == BLANK { String::new() } else { colors(cell, (x, y)) };
        if code != last {
            text += if last.is_empty() { "" } else { RESET };
            if !code.is_empty() {
                text += &format!("\x1b[{code}m");
            }
            last = code;
        }
        text.push(cell.sign);
    }
    text += if last.is_empty() { "" } else { RESET };
    text
}

fn colors(what: &Cell, place: (usize, usize)) -> String {
    cell(what.front, what.back, what.bold, place)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ansi::strip;

    fn seen(canvas: &Canvas) -> Vec<String> {
        canvas.lines().iter().map(|line| strip(line)).collect()
    }

    #[test]
    fn sprites_let_the_ground_shine_through() {
        let mut canvas = Canvas::new(6, 2);
        canvas.write(0, 0, "......", Role::Soft);
        canvas.sprite(1, 0, &["a b".into(), "🦀!".into()], Role::You);
        canvas.write(-2, 1, "xyz", Role::Text);
        canvas.write(5, 1, "long", Role::Text);
        assert_eq!(seen(&canvas), [".a.b..", "z🦀! l"]);
    }

    #[test]
    fn a_shake_moves_everything() {
        let mut canvas = Canvas::new(4, 1);
        canvas.write(0, 0, "abcd", Role::Text);
        canvas.shake(1);
        assert_eq!(seen(&canvas), [" abc"]);
        canvas.shake(-2);
        assert_eq!(seen(&canvas), ["bc  "]);
    }

    #[test]
    fn two_pixels_share_a_cell() {
        let mut canvas = Canvas::new(2, 1);
        canvas.pixel(0, 1, Ink::Rgb([0, 0, 255]));
        assert_eq!(seen(&canvas), ["▄ "]);
        canvas.pixel(0, 0, Ink::Rgb([255, 0, 0]));
        canvas.pixel(9, 9, Ink::Rgb([1, 1, 1]));
        assert_eq!(seen(&canvas), ["▀ "]);
        assert_eq!((canvas.cells[0].front, canvas.cells[0].back), (Ink::Rgb([255, 0, 0]), Some(Ink::Rgb([0, 0, 255]))));
    }
}
