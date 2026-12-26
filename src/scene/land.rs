use super::ease;
use crate::dice;
use crate::ui::{Canvas, Film, Ink, Rgb, Role, has_colors};
use crate::world::Land;

const REACH: f32 = 13.0;
const REVEAL: usize = 14;
const BRIGHT: f32 = 0.62;
const HAZY: f32 = 0.34;

pub struct Place {
    pub number: u32,
    pub land: Land,
    pub light: f32,
    pub is_cleared: bool,
}

pub struct Lands {
    pub places: Vec<Place>,
    pub sea: Land,
    pub fog: Land,
    pub haze: Land,
    pub here: Option<(usize, f32)>,
    pub width: usize,
    pub rows: usize,
}

impl Lands {
    fn spot(&self, place: usize) -> (f32, f32) {
        let (width, height) = (self.width as f32, 2.0 * self.rows as f32);
        let below = self.places.len().div_ceil(2);
        let (column, columns, row) = match place < below {
            true => (place, below, 0.74),
            false => (self.places.len() - 1 - place, self.places.len() - below, 0.27),
        };
        let bend = if column % 2 == 0 { 0.08 } else { -0.07 };
        let part = (column as f32 + 0.5) / columns.max(1) as f32;
        (width * part, height * (row + bend))
    }

    fn way(&self, place: usize, part: f32) -> (f32, f32) {
        let (from, to) = (self.spot(place), self.spot((place + 1).min(self.places.len() - 1)));
        (from.0 + (to.0 - from.0) * part, from.1 + (to.1 - from.1) * part)
    }

    fn color(&self, x: usize, y: usize, shown: f32) -> Rgb {
        let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
        let far = |place: usize| {
            let (a, b) = self.spot(place);
            (px - a).hypot((py - b) * 1.15)
        };
        let distances = (0..self.places.len()).map(|place| (place, far(place)));
        let (near, distance) = distances.min_by(|a, b| a.1.total_cmp(&b.1)).unwrap_or((0, f32::MAX));
        let grain = 0.6 * noise(px / 5.0, py / 5.0) + 0.4 * noise(px / 2.0, py / 2.0);
        let glow = |(place, spot): (usize, &Place)| {
            let shown = (shown * self.places.len() as f32 - place as f32).clamp(0.0, 1.0);
            spot.light * shown - far(place) / (0.9 * self.width as f32)
        };
        let light = self.places.iter().enumerate().map(glow).fold(0.0, f32::max) + 0.12 * (grain - 0.5);
        let is_sea = distance > REACH * self.width as f32 / 60.0 + 4.0 * grain;
        let ground = if is_sea { &self.sea } else { &self.places[near].land };
        let ground = match light {
            light if light > BRIGHT => ground,
            light if light > HAZY => &self.haze,
            _ => &self.fog,
        };
        ground[usize::from(grain < 0.5)]
    }
}

impl Film for Lands {
    fn size(&self) -> (usize, usize) {
        (self.width, self.rows)
    }

    fn frames(&self) -> usize {
        REVEAL
    }

    fn draw(&self, frame: usize, canvas: &mut Canvas) {
        let shown = 0.2 + 0.8 * ease(frame, REVEAL - 1);
        for y in 0..2 * self.rows {
            for x in 0..self.width {
                canvas.pixel(x as i32, y as i32, Ink::Rgb(self.color(x, y, shown)));
            }
        }
        for (place, spot) in self.places.iter().enumerate().filter(|(_, spot)| spot.light > 0.0) {
            for step in 1..5 {
                let (x, y) = self.way(place, step as f32 / 5.0);
                if spot.is_cleared {
                    canvas.write(x as i32, y as i32 / 2, "·", Role::Text);
                }
            }
            let (x, y) = self.spot(place);
            let (sign, number) = (if spot.is_cleared { "◆" } else { "◇" }, spot.number.to_string());
            if !has_colors() {
                canvas.hole(x as i32 - 1, y as i32 / 2, number.len() + 3);
            }
            canvas.shout(x as i32, y as i32 / 2, sign, Role::Text);
            canvas.write(x as i32 + 1, y as i32 / 2, &number, Role::Text);
        }
        if let Some((place, part)) = self.here {
            let (x, y) = self.way(place, part);
            canvas.write(x as i32 - 1, y as i32 / 2 - 1, "🦀", Role::You);
        }
    }
}

pub(super) fn noise(x: f32, y: f32) -> f32 {
    let at = |a: f32, b: f32| {
        let seed = dice::hash(&[(a as i32).to_le_bytes(), (b as i32).to_le_bytes()].concat());
        (seed >> 11) as f32 % 1000.0 / 1000.0
    };
    let soft = |part: f32| part * part * (3.0 - 2.0 * part);
    let (left, top) = (x.floor(), y.floor());
    let (u, v) = (soft(x - left), soft(y - top));
    let row = |y: f32| at(left, y) * (1.0 - u) + at(left + 1.0, y) * u;
    row(top) * (1.0 - v) + row(top + 1.0) * v
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAND: Land = [[1, 1, 1], [2, 2, 2]];

    fn lands(lights: &[f32]) -> Lands {
        let place = |(number, light): (usize, &f32)| Place {
            number: number as u32,
            land: LAND,
            light: *light,
            is_cleared: *light == 1.0,
        };
        let places = lights.iter().enumerate().map(place).collect();
        let (sea, fog, haze) = ([[9; 3]; 2], [[0; 3]; 2], [[5; 3]; 2]);
        Lands { places, sea, fog, haze, here: None, width: 48, rows: 17 }
    }

    #[test]
    fn only_places_with_light_come_out_of_the_fog() {
        let lands = lands(&[1.0, 1.0, 0.0, 0.0]);
        let seen = |place: usize| {
            let (x, y) = lands.spot(place);
            LAND.contains(&lands.color(x as usize, y as usize, 1.0))
        };
        assert_eq!([0, 1, 2, 3].map(seen), [true, true, false, false]);
    }

    #[test]
    fn every_place_is_on_the_map() {
        for count in 1..=11 {
            let lands = lands(&vec![1.0; count]);
            let inside = |(x, y): (f32, f32)| x > 1.0 && x < 47.0 && y > 1.0 && y < 33.0;
            assert!((0..count).all(|place| inside(lands.spot(place))), "{count}");
        }
    }
}
