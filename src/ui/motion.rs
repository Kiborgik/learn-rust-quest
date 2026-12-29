use super::canvas::Canvas;
use super::page::Stage;
use super::{flush, skin, weather};
use std::thread::sleep;
use std::time::Duration;

pub const BLINK: Duration = Duration::from_millis(40);
pub const GLANCE: usize = 15;
const PER_WORD: usize = 9;
const LONGEST: usize = 75;
const START: &str = "\x1b[?2026h\x1b[?25l";
const END: &str = "\x1b[?25h\x1b[?2026l";

pub trait Film {
    fn size(&self) -> (usize, usize);
    fn frames(&self) -> usize;
    fn draw(&self, frame: usize, canvas: &mut Canvas);

    fn pause(&self) -> Duration {
        BLINK
    }

    fn in_words(&self) -> String {
        String::new()
    }

    fn is_outside(&self, _: usize) -> bool {
        false
    }
}

pub struct Blank;

impl Film for Blank {
    fn size(&self) -> (usize, usize) {
        (0, 0)
    }

    fn frames(&self) -> usize {
        1
    }

    fn draw(&self, _: usize, _: &mut Canvas) {}
}

pub struct Sequence(pub Vec<Box<dyn Film>>);

impl Sequence {
    fn at(&self, frame: usize) -> Option<(&dyn Film, usize)> {
        let mut left = frame;
        for film in &self.0 {
            if left < film.frames() {
                return Some((&**film, left));
            }
            left -= film.frames();
        }
        None
    }
}

impl Film for Sequence {
    fn size(&self) -> (usize, usize) {
        self.0.iter().map(|film| film.size()).fold((0, 0), |a, b| (a.0.max(b.0), a.1.max(b.1)))
    }

    fn frames(&self) -> usize {
        self.0.iter().map(|film| film.frames()).sum()
    }

    fn in_words(&self) -> String {
        self.0.last().map_or(String::new(), |film| film.in_words())
    }

    fn is_outside(&self, frame: usize) -> bool {
        self.at(frame).is_some_and(|(film, left)| film.is_outside(left))
    }

    fn draw(&self, frame: usize, canvas: &mut Canvas) {
        if let Some((film, left)) = self.at(frame) {
            film.draw(left, canvas);
        }
    }
}

pub struct Still(pub Box<dyn Film>);

impl Film for Still {
    fn size(&self) -> (usize, usize) {
        self.0.size()
    }

    fn frames(&self) -> usize {
        1
    }

    fn in_words(&self) -> String {
        self.0.in_words()
    }

    fn is_outside(&self, _: usize) -> bool {
        self.0.is_outside(self.0.frames() - 1)
    }

    fn draw(&self, _: usize, canvas: &mut Canvas) {
        self.0.draw(self.0.frames() - 1, canvas);
    }
}

pub struct Held(pub Box<dyn Film>, pub usize);

impl Held {
    fn within(&self, frame: usize) -> usize {
        frame.min(self.0.frames() - 1)
    }
}

impl Film for Held {
    fn size(&self) -> (usize, usize) {
        self.0.size()
    }

    fn frames(&self) -> usize {
        self.0.frames() + self.1
    }

    fn in_words(&self) -> String {
        self.0.in_words()
    }

    fn is_outside(&self, frame: usize) -> bool {
        self.0.is_outside(self.within(frame))
    }

    fn draw(&self, frame: usize, canvas: &mut Canvas) {
        self.0.draw(self.within(frame), canvas);
    }
}

pub fn reading(words: &str) -> usize {
    (GLANCE + PER_WORD * words.split_whitespace().count()).min(LONGEST)
}

pub fn picture(film: &dyn Film, frame: usize) -> Vec<String> {
    let (width, height) = film.size();
    let mut canvas = Canvas::new(width, height);
    film.draw(frame, &mut canvas);
    if film.is_outside(frame) {
        canvas.fall(weather(), frame);
    }
    canvas.lines()
}

pub fn still(film: &dyn Film) -> Vec<String> {
    picture(film, film.frames().saturating_sub(1))
}

#[cfg(test)]
pub fn stays(film: &dyn Film) -> Duration {
    let last = still(film);
    let same = (0..film.frames()).rev().take_while(|frame| picture(film, *frame) == last).count();
    film.pause() * same as u32
}

pub fn play(film: &dyn Film, stage: Option<Stage>, stop: &dyn Fn() -> bool) {
    let last = film.frames().saturating_sub(1);
    let mut frame = 0;
    while frame <= last && show_at(&picture(film, frame), stage) {
        rest(film.pause());
        frame = if stop() && frame < last { last } else { frame + 1 };
    }
}

pub fn play_while(film: &dyn Film, stage: Option<Stage>, more: &dyn Fn() -> bool) -> usize {
    let mut frame = 0;
    while more() {
        show_at(&picture(film, frame), stage);
        rest(film.pause());
        frame += 1;
    }
    frame
}

pub fn show_at(lines: &[String], stage: Option<Stage>) -> bool {
    let Some((up, left)) = stage.and_then(|stage| Some((stage.up()?, stage.left))) else { return false };
    let mut text = format!("{START}\x1b7");
    for (line, up) in lines.iter().zip((1..=up).rev()) {
        text += &format!("\x1b8\x1b[{up}A\r");
        if left > 0 {
            text += &format!("\x1b[{left}C");
        }
        text += line;
    }
    print!("{}", skin::on_ground(&format!("{text}\x1b8{END}"), false));
    flush();
    true
}

pub fn rest(time: Duration) {
    sleep(if cfg!(test) { Duration::from_millis(1) } else { time });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::{Role, Shot, page, stage};
    use std::cell::Cell;

    struct Countdown;

    impl Film for Countdown {
        fn size(&self) -> (usize, usize) {
            (3, 1)
        }

        fn frames(&self) -> usize {
            4
        }

        fn draw(&self, frame: usize, canvas: &mut Canvas) {
            canvas.write(0, 0, &(3 - frame).to_string(), Role::Gold);
        }
    }

    #[test]
    fn a_page_keeps_the_last_picture() {
        assert_eq!(still(&Countdown).iter().map(|line| crate::ansi::strip(line)).collect::<Vec<_>>(), ["0  "]);
    }

    #[test]
    fn a_stopped_film_jumps_to_its_end() {
        let asked = Cell::new(0);
        let stop = || {
            asked.set(asked.get() + 1);
            true
        };
        play(&Countdown, None, &stop);
        assert_eq!(asked.get(), 0);
        play(&Countdown, page(&[Shot::BIG], &|shot| stage(&Countdown, shot)), &stop);
        assert_eq!(asked.get(), 2);
    }

    struct Outside;

    impl Film for Outside {
        fn size(&self) -> (usize, usize) {
            (1, 1)
        }

        fn frames(&self) -> usize {
            2
        }

        fn is_outside(&self, _: usize) -> bool {
            true
        }

        fn draw(&self, _: usize, _: &mut Canvas) {}
    }

    #[test]
    fn a_held_film_keeps_its_last_picture() {
        let film = Held(Box::new(Countdown), 3);
        assert_eq!(film.frames(), 7);
        assert!((3..7).all(|frame| picture(&film, frame) == still(&Countdown)));
    }

    #[test]
    fn more_words_stay_longer_but_not_forever() {
        let [sign, sentence, page] = [1, 7, 500].map(|words| BLINK * reading(&"word ".repeat(words)) as u32);
        assert!(sign >= Duration::from_millis(600), "{sign:?}");
        assert!(sentence >= Duration::from_millis(2_500), "{sentence:?}");
        assert!(page <= Duration::from_secs(3), "{page:?}");
    }

    #[test]
    fn it_only_snows_while_a_film_is_outside() {
        let film = Sequence(vec![Box::new(Countdown), Box::new(Outside), Box::new(Countdown)]);
        let outside: Vec<usize> = (0..film.frames()).filter(|frame| film.is_outside(*frame)).collect();
        assert_eq!(outside, [4, 5]);
        assert!(Held(Box::new(Outside), 3).is_outside(4));
    }
}
