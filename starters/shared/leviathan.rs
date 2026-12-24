use crate::Study;
use std::io::{self, Read};

const LINES: u64 = 60_000;
const SLOWEST: u64 = 31_337;
const LEVELS: [&str; 5] = ["INFO", "INFO", "INFO", "WARN", "ERROR"];

pub struct Leviathan {
    next: u64,
    mouth: Vec<u8>,
}

fn level(number: u64) -> &'static str {
    LEVELS[(number * 7919 / 13 % 5) as usize]
}

fn message(number: u64) -> Vec<u8> {
    let mut message = format!("barrel {number} rolled").into_bytes();
    if number % 14 == 3 || number == SLOWEST {
        message.extend([b' ', 0xFF, 0xC3, b' ']);
        message.extend(b"in seaweed");
    }
    message
}

fn millis(number: u64) -> u64 {
    if number == SLOWEST { 9001 } else { number * 104_729 % 900 }
}

fn line(number: u64) -> Vec<u8> {
    let mut line = format!("{} {} ", level(number), millis(number)).into_bytes();
    line.extend(message(number));
    let end: &[u8] = match number {
        LINES => b"",
        _ if number.is_multiple_of(10) => b"\r\n",
        _ if number.is_multiple_of(77) => b"\n\n",
        _ => b"\n",
    };
    line.extend(end);
    line
}

impl Read for Leviathan {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        if self.mouth.is_empty() && self.next <= LINES {
            self.mouth = line(self.next);
            self.next += 1;
        }
        let size = self.mouth.len().min(out.len());
        out[..size].copy_from_slice(&self.mouth[..size]);
        self.mouth.drain(..size);
        Ok(size)
    }
}

pub fn surface() -> Leviathan {
    Leviathan { next: 1, mouth: Vec::new() }
}

pub fn depth(study: io::Result<Study>) -> u32 {
    let study = match study {
        Ok(study) => study,
        Err(error) => {
            println!("study returned an error: {error}");
            return 100;
        }
    };
    let mut missing = 0;
    for name in ["INFO", "WARN", "ERROR"] {
        let there = (1..=LINES).filter(|number| level(*number) == name).count() as u64;
        let found = study.levels.get(name).copied().unwrap_or(0);
        println!("{name}: you read {found} of {there} lines.");
        missing += there.abs_diff(found);
    }
    let strange: u64 =
        study.levels.iter().filter(|(name, _)| !LEVELS.contains(&name.as_str())).map(|(_, count)| count).sum();
    if strange > 0 {
        println!("{strange} lines have a level that doesn't exist.");
    }
    let slowest = String::from_utf8_lossy(&message(SLOWEST)).into_owned();
    let slowest_is_right = study.slowest == Some((9001, slowest));
    if !slowest_is_right {
        println!("This is not the slowest message: {:?}", study.slowest);
    }
    let percent = ((missing + strange) * 100).div_ceil(LINES).min(100) as u32;
    percent.max(u32::from(!slowest_is_right))
}
