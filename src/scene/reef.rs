use super::between;
use super::land::noise;
use crate::dice;
use crate::ui::{Canvas, Film, Ink, Role, has_smooth_light};
use crate::world::{Drawing, width};

const SAND: usize = 2;
const BUBBLES: u8 = 9;
const APART: usize = 34;
const FISH_APART: usize = 15;
const SPREAD: f32 = 0.618_034;
const COLORS: [Role; 5] = [Role::You, Role::Gold, Role::Foe, Role::Good, Role::Text];
const WATER: [[f32; 3]; 2] = [[24.0, 84.0, 104.0], [6.0, 24.0, 44.0]];
const BEACH: [[f32; 3]; 2] = [[150.0, 122.0, 78.0], [96.0, 74.0, 46.0]];
const CRAB: [&str; 2] = ["\\/oo\\/", " '--'"];

pub struct Reef<'a> {
    pub plants: Vec<(f32, bool)>,
    pub fish: usize,
    pub animals: usize,
    pub gold: usize,
    pub schools: Vec<&'a [Drawing]>,
    pub giants: Vec<&'a [Drawing]>,
    pub room: usize,
    pub rows: usize,
}

struct Swim {
    place: usize,
    apart: usize,
    speed: f32,
    count: usize,
}

impl Reef<'_> {
    fn ground(&self) -> usize {
        self.rows - SAND
    }

    fn water(&self, frame: usize, canvas: &mut Canvas) {
        let (high, floor) = (2 * self.rows, 2 * self.ground());
        for y in 0..high {
            for x in 0..self.room {
                let is_sand = y >= floor;
                let [top, bottom] = if is_sand { BEACH } else { WATER };
                let part = if is_sand { (y - floor) as f32 / (high - floor) as f32 } else { y as f32 / floor as f32 };
                let ray = noise((x as f32 + y as f32 * 0.6) / 9.0 + frame as f32 / 40.0, 3.0) - 0.5;
                let light = if is_sand { 1.0 } else { 1.0 + ray * 0.7 * (1.0 - part) };
                let color = [0, 1, 2].map(|i| (between(top[i], bottom[i], part) * light).clamp(0.0, 255.0) as u8);
                canvas.pixel(x as i32, y as i32, Ink::Rgb(color));
            }
        }
    }

    fn plants(&self, frame: usize, canvas: &mut Canvas) {
        let most = self.ground().saturating_sub(5) as f32;
        for (place, (growth, is_whole)) in self.plants.iter().enumerate().filter(|(_, (growth, _))| *growth > 0.0) {
            let x = (((place as f32 + 0.5) * SPREAD).fract() * (self.room - 2) as f32) as i32 + 1;
            let luck = dice::hash(&[place as u8, b'p']) as usize;
            let high = (1.0 + growth * most * (0.55 + (luck % 45) as f32 / 100.0)) as usize;
            let role = [Role::Good, Role::Link, Role::Good][luck % 3];
            for step in 0..high {
                let sway = (frame / 9 + step / 2 + luck).is_multiple_of(2);
                let sign = if (step.is_multiple_of(2)) == sway { "(" } else { ")" };
                canvas.write(x, (self.ground() - 1 - step) as i32, sign, role);
            }
            if *is_whole {
                canvas.shout(x, (self.ground() - 1).saturating_sub(high) as i32, "@", COLORS[luck % 3]);
            }
        }
    }

    fn swim(&self, frame: usize, drawings: &[Drawing], swim: Swim, role: Role, y: i32, canvas: &mut Canvas) {
        let goes_right = swim.place.is_multiple_of(2);
        let drawing = &drawings[usize::from(!goes_right) % drawings.len()];
        let wide = width(drawing);
        let lap = (self.room + wide).max(swim.count.div_ceil(2) * swim.apart);
        let way =
            ((frame as f32 * swim.speed) as usize + swim.place / 2 * swim.apart + wide + swim.place % 2 * 9) % lap;
        let x = if goes_right { way as i32 - wide as i32 } else { self.room as i32 - way as i32 };
        canvas.sprite(x, y, drawing, role);
    }
}

impl Film for Reef<'_> {
    fn size(&self) -> (usize, usize) {
        (self.room, self.rows)
    }

    fn frames(&self) -> usize {
        1
    }

    fn draw(&self, frame: usize, canvas: &mut Canvas) {
        if has_smooth_light() {
            self.water(frame, canvas);
        } else {
            canvas.write(0, self.ground() as i32, &"~".repeat(self.room), Role::Line);
        }
        self.plants(frame, canvas);
        for place in 0..self.animals.min(self.animals * self.giants.len()) {
            let luck = dice::hash(&[place as u8, b'g']) as usize;
            let y = 1 + (luck % (self.ground().saturating_sub(7)).max(1)) as i32;
            let swim = Swim { place, apart: APART, speed: 0.16, count: self.animals };
            self.swim(
                frame,
                self.giants[place % self.giants.len()],
                swim,
                COLORS[(place + 1) % COLORS.len()],
                y,
                canvas,
            );
        }
        for place in 0..self.fish.min(self.fish * self.schools.len()) {
            let luck = dice::hash(&[place as u8, b'f']) as usize;
            let y = 1 + (luck % (self.ground() - 3)) as i32;
            let swim = Swim { place, apart: FISH_APART, speed: 0.3 + (luck % 4) as f32 * 0.05, count: self.fish };
            self.swim(
                frame,
                self.schools[luck / 7 % self.schools.len()],
                swim,
                COLORS[place % COLORS.len()],
                y,
                canvas,
            );
        }
        for bubble in 0..BUBBLES {
            let luck = dice::hash(&[bubble, b'b']) as usize;
            let y = self.ground() as i32 - 2 - ((frame / 4 + luck) % self.ground()) as i32;
            let x = (luck / 13 % self.room) as i32 + (frame as i32 / 8 + luck as i32 % 5) % 2;
            canvas.write(x, y, if luck.is_multiple_of(3) { "O" } else { "o" }, Role::Link);
        }
        for coin in 0..self.gold.min(self.room / 3) {
            let x = dice::hash(&[coin as u8, b'$']) as usize % self.room;
            canvas.shout(x as i32, self.ground() as i32 + (coin % SAND) as i32, "$", Role::Gold);
        }
        let way = frame / 5 % (2 * (self.room - 8));
        let x = if way < self.room - 8 { way } else { 2 * (self.room - 8) - way };
        for (row, line) in CRAB.iter().enumerate() {
            canvas.shout(x as i32, (self.ground() - 2 + row) as i32, line, Role::You);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ansi::strip;
    use crate::ui::picture;

    #[test]
    fn a_new_reef_is_empty_and_a_full_one_is_alive() {
        let art = &crate::world::open().unwrap().art;
        let reef = |growth: f32, fish: usize, animals: usize| Reef {
            plants: vec![(growth, growth >= 1.0); 5],
            fish,
            animals,
            gold: fish,
            schools: art.swimmers("fish"),
            giants: art.swimmers("animal"),
            room: 80,
            rows: 18,
        };
        let seen = |film: Reef| picture(&film, 200).iter().map(|line| strip(line) + "\n").collect::<String>();
        let (new, old) = (seen(reef(0.0, 0, 0)), seen(reef(1.0, 12, 4)));
        assert!(new.contains("oo") && !new.contains(['(', '@', '$', '>']));
        assert!(old.contains('@') && old.contains('$') && old.contains(['>', '<']));
    }
}
