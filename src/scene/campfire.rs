use super::between;
use super::land::noise;
use crate::dice;
use crate::ui::{Canvas, Film, Ink, Rgb, Role, has_smooth_light};
use crate::world::{Drawing, width};
use std::time::{Duration, Instant};

const ROWS: usize = 15;
const FIRE_WIDE: i32 = 11;
const FIRE_HIGH: i32 = 13;
const STARS: u8 = 26;
const MOON_WAY: f32 = 4.0;
const LOGS: &str = "=/=\\_/=\\=";
const HEAT: [(f32, Rgb, Role); 4] = [
    (0.78, [255, 236, 160], Role::Gold),
    (0.52, [255, 176, 56], Role::You),
    (0.3, [232, 92, 32], Role::Bad),
    (0.14, [140, 36, 24], Role::Line),
];

pub struct Campfire {
    pub crab: Drawing,
    pub friend: String,
    pub moon: Drawing,
    pub sun: Drawing,
    pub since: Instant,
    pub goal: Duration,
    pub room: usize,
}

impl Campfire {
    fn sky(&self, frame: usize, canvas: &mut Canvas) {
        for star in 0..STARS {
            let luck = dice::hash(&[star, b's']);
            let (x, y) = ((luck % self.room as u64) as i32, (luck / 97 % 6) as i32);
            let shines = !(luck + frame as u64 / 9).is_multiple_of(5);
            canvas.write(x, y, if luck % 7 == 0 { "+" } else { "." }, if shines { Role::Soft } else { Role::Line });
        }
        let part = (self.since.elapsed().as_secs_f32() / self.goal.as_secs_f32()).min(1.0);
        let light = if part < 1.0 { &self.moon } else { &self.sun };
        let x = between(1.0, (self.room - width(light) - 1) as f32, part);
        let y = MOON_WAY * (1.0 - (part * std::f32::consts::PI).sin());
        canvas.sprite(x as i32, y as i32, light, if part < 1.0 { Role::Text } else { Role::Gold });
    }

    fn fire(&self, frame: usize, canvas: &mut Canvas) {
        let (middle, bottom) = (self.room as i32 / 2, 2 * (ROWS as i32 - 2));
        for y in 0..FIRE_HIGH {
            for x in -FIRE_WIDE..=FIRE_WIDE {
                let (side, height) = (x.abs() as f32 / FIRE_WIDE as f32, y as f32 / FIRE_HIGH as f32);
                let flicker = noise(x as f32 * 0.33 + 50.0, y as f32 * 0.3 - frame as f32 * 0.38 + 5_000.0);
                let heat = 1.15 - side * (1.3 + height * 1.7) - height * 0.95 + (flicker - 0.5) * 0.95;
                if let Some((_, color, role)) = HEAT.iter().find(|(least, ..)| heat > *least) {
                    let ink = if has_smooth_light() { Ink::Rgb(*color) } else { Ink::Role(*role) };
                    canvas.pixel(middle + x, bottom - y, ink);
                }
            }
        }
        canvas.write(middle - LOGS.len() as i32 / 2, ROWS as i32 - 2, LOGS, Role::Soft);
    }
}

impl Film for Campfire {
    fn size(&self) -> (usize, usize) {
        (self.room, ROWS)
    }

    fn is_outside(&self, _: usize) -> bool {
        true
    }

    fn frames(&self) -> usize {
        1
    }

    fn draw(&self, frame: usize, canvas: &mut Canvas) {
        self.sky(frame, canvas);
        canvas.write(0, ROWS as i32 - 1, &"_".repeat(self.room), Role::Line);
        self.fire(frame, canvas);
        let ground = (ROWS - 1 - self.crab.len()) as i32;
        let breath = i32::from(frame / 18 % 2 == 1);
        canvas.sprite(1, ground, &self.crab, Role::You);
        for (sleep, sign) in ["z", "Z", "z"].iter().enumerate() {
            let time = (frame / 6 + 4 * sleep) % 12;
            canvas.write(
                width(&self.crab) as i32 + 1 + time as i32 / 3,
                ground - time as i32 / 2 + breath,
                sign,
                Role::Soft,
            );
        }
        canvas.write(
            self.room as i32 - self.friend.chars().count() as i32 - 4,
            ROWS as i32 - 2,
            &self.friend,
            Role::Good,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ansi::strip;
    use crate::ui::picture;

    #[test]
    fn the_moon_crosses_the_sky_while_you_rest() {
        let film = |goal: u64| Campfire {
            crab: vec!["crab".into()],
            friend: "(^v^)".into(),
            moon: vec!["MOON".into()],
            sun: vec!["SUN".into()],
            since: Instant::now(),
            goal: Duration::from_secs(goal),
            room: 48,
        };
        let seen = |goal: u64| picture(&film(goal), 3).iter().map(|line| strip(line) + "\n").collect::<String>();
        assert!(seen(1_000).lines().any(|line| line.find("MOON").is_some_and(|x| x < 4)));
        assert!(seen(0).contains("SUN") && seen(0).contains("(^v^)") && seen(0).contains("crab"));
    }
}
