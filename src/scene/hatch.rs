use crate::ui::{Canvas, Film, Role};
use crate::world::{Drawing, width};

const ROWS: usize = 7;
const CRAB: i32 = 3;
const EGG: i32 = 6;
const LOGO: i32 = 21;
const CRACKS: usize = 14;
const OPENS: usize = 24;
const SPEED: usize = 2;
const BAND: usize = 5;
const ROUNDS: usize = 2;

pub struct Hatch {
    pub egg: Drawing,
    pub cracked: Drawing,
    pub poof: Drawing,
    pub crab: Drawing,
    pub logo: Drawing,
}

impl Hatch {
    fn round(&self) -> usize {
        (width(&self.logo) + self.logo.len() + BAND) / SPEED + 1
    }

    fn light(&self, time: usize, canvas: &mut Canvas) {
        let front = time % self.round() * SPEED;
        let is_known = time >= self.round();
        for (y, row) in self.logo.iter().enumerate() {
            for (x, sign) in row.chars().enumerate().filter(|(x, _)| is_known || x + y <= front) {
                let is_lit = (x + y..x + y + BAND).contains(&front) && time < ROUNDS * self.round();
                let role = if is_lit { Role::Gold } else { Role::You };
                canvas.shout(LOGO + x as i32, y as i32, &sign.to_string(), role);
            }
        }
    }
}

impl Film for Hatch {
    fn size(&self) -> (usize, usize) {
        (LOGO as usize + width(&self.logo), ROWS)
    }

    fn frames(&self) -> usize {
        OPENS + ROUNDS * self.round() + 1
    }

    fn draw(&self, frame: usize, canvas: &mut Canvas) {
        let top = |drawing: &Drawing| (ROWS - drawing.len()) as i32;
        let Some(time) = frame.checked_sub(OPENS) else {
            let egg = if frame < CRACKS { &self.egg } else { &self.cracked };
            let shake = if frame % 7 < 3 { [1, -1, 0][frame % 7] } else { 0 };
            canvas.sprite(EGG + shake, top(egg), egg, Role::Gold);
            return;
        };
        canvas.sprite(CRAB, top(&self.crab), &self.crab, Role::You);
        if time < 3 {
            canvas.sprite(CRAB, top(&self.poof), &self.poof, Role::Gold);
        }
        self.light(time, canvas);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ansi::strip;
    use crate::ui::picture;

    #[test]
    fn a_crab_comes_out_of_the_egg() {
        let art = |text: &str| text.lines().map(String::from).collect::<Drawing>();
        let film =
            Hatch { egg: art("(  )"), cracked: art("(\\/)"), poof: art("*"), crab: art("oo"), logo: art("RUST") };
        let seen = |frame: usize| picture(&film, frame).iter().map(|line| strip(line)).collect::<String>();
        assert!(seen(0).contains("(  )") && !seen(0).contains("oo") && !seen(0).contains("RUST"));
        assert!(seen(CRACKS).contains("(\\/)"));
        assert!(seen(film.frames()).contains("oo") && seen(film.frames()).contains("RUST"));
    }
}
