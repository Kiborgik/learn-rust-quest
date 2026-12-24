use super::{Style, bar_with, dim, flush, plain, yellow};
use std::thread::sleep;
use std::time::Duration;

const MOST_FRAMES: u32 = 12;
const BAR_WIDTH: usize = 20;

pub fn count_up(prefix: &str, to: u32) {
    if plain() {
        print!("{prefix}+{to} XP");
        return;
    }
    animate(to, Duration::from_millis(25), |now| format!("{prefix}{}", yellow(format!("+{now} XP"))));
}

pub fn drain_bar(prefix: &str, from: u32, total: u32, color: Style) {
    if plain() {
        return;
    }
    animate(from, Duration::from_millis(90), |gone| {
        let left = from - gone;
        format!("{prefix}{} {}   ", bar_with(left, total, BAR_WIDTH, color), dim(format!("{left}/{total}")))
    });
    println!();
}

pub fn shine(prefix: &str, text: &str, color: Style) {
    if !plain() {
        let letters: Vec<char> = text.chars().collect();
        animate(letters.len() as u32, Duration::from_millis(18), |lit| {
            let (bright, dark) = letters.split_at(lit as usize);
            format!("{prefix}{}{}", color(bright.iter().collect()), dim(dark.iter().collect::<String>()))
        });
    }
    println!("{}{prefix}{}", if plain() { "" } else { "\r" }, color(text.to_string()));
}

fn animate(end: u32, pause: Duration, draw: impl Fn(u32) -> String) {
    let frames = end.clamp(1, MOST_FRAMES);
    for frame in 1..=frames {
        print!("\r{}", draw(end * frame / frames));
        flush();
        sleep(pause);
    }
}
