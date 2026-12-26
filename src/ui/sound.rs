use std::fmt::Display;
use std::str::FromStr;

const RATE: u32 = 22_050;
const LOUD: f32 = 5_500.0;
const NAMES: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
const A4: i32 = 57;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Wave {
    Square,
    Thin,
    Soft,
    Noise,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Tune {
    wave: Wave,
    beat: u32,
    notes: Vec<(f32, u32)>,
}

const WAVES: &[(&str, Wave)] =
    &[("square", Wave::Square), ("thin", Wave::Thin), ("soft", Wave::Soft), ("noise", Wave::Noise)];

fn pitch(note: &str) -> Option<f32> {
    if note == "-" {
        return Some(0.0);
    }
    let (name, octave) = note.split_at_checked(note.len().checked_sub(1)?)?;
    let key = NAMES.iter().position(|known| *known == name)? as i32 + 12 * octave.parse::<i32>().ok()?;
    Some(440.0 * 2_f32.powf((key - A4) as f32 / 12.0))
}

impl FromStr for Tune {
    type Err = String;

    fn from_str(text: &str) -> Result<Tune, String> {
        let bad = |what: &dyn Display| format!("a tune is a wave, a beat and notes: {what}");
        let mut words = text.split_whitespace();
        let (wave, beat) = (words.next().unwrap_or_default(), words.next().unwrap_or_default());
        let (_, wave) = WAVES.iter().find(|(name, _)| *name == wave).ok_or_else(|| bad(&wave))?;
        let note = |word: &str| {
            let (name, beats) = word.split_once(':').unwrap_or((word, "1"));
            Some((pitch(name)?, beats.parse().ok()?))
        };
        let notes = words.map(|word| note(word).ok_or_else(|| bad(&word))).collect::<Result<Vec<_>, _>>()?;
        Ok(Tune { wave: *wave, beat: beat.parse().map_err(|_| bad(&beat))?, notes })
    }
}

impl Tune {
    fn samples(&self) -> Vec<i16> {
        let mut samples = Vec::new();
        let mut noise = 0xACE1_u16;
        for (pitch, beats) in &self.notes {
            let length = RATE * self.beat * beats / 1000;
            for i in 0..length {
                let turn = (i as f32 * pitch / RATE as f32).fract();
                let fade = (1.0 - i as f32 / length as f32).powf(0.6) * (i as f32 / 60.0).min(1.0);
                if i % (RATE / (pitch.max(1.0) as u32 * 8).max(1)).max(1) == 0 {
                    noise = noise >> 1 ^ if noise & 1 == 1 { 0xB400 } else { 0 };
                }
                let value = match self.wave {
                    _ if *pitch == 0.0 => 0.0,
                    Wave::Square => {
                        if turn < 0.5 {
                            1.0
                        } else {
                            -1.0
                        }
                    }
                    Wave::Thin => {
                        if turn < 0.25 {
                            1.0
                        } else {
                            -0.33
                        }
                    }
                    Wave::Soft => 1.0 - 4.0 * (turn - 0.5).abs(),
                    Wave::Noise => {
                        if noise & 1 == 1 {
                            1.0
                        } else {
                            -1.0
                        }
                    }
                };
                samples.push((value * fade * LOUD) as i16);
            }
        }
        samples
    }

    pub fn wav(&self) -> Vec<u8> {
        let data: Vec<u8> = self.samples().iter().flat_map(|sample| sample.to_le_bytes()).collect();
        let size = data.len() as u32;
        let mut wav = Vec::with_capacity(44 + data.len());
        wav.extend(b"RIFF");
        wav.extend((36 + size).to_le_bytes());
        wav.extend(b"WAVEfmt ");
        wav.extend(16_u32.to_le_bytes());
        wav.extend([1_u16, 1].iter().flat_map(|value| value.to_le_bytes()));
        wav.extend([RATE, 2 * RATE].iter().flat_map(|value| value.to_le_bytes()));
        wav.extend([2_u16, 16].iter().flat_map(|value| value.to_le_bytes()));
        wav.extend(b"data");
        wav.extend(size.to_le_bytes());
        wav.extend(data);
        wav
    }

    pub fn play(&self) {
        if !cfg!(test) {
            speaker::play(self.wav());
        }
    }
}

#[cfg(windows)]
mod speaker {
    use core::ffi::c_void;
    use std::ptr::null;
    use std::sync::Mutex;

    const NOW: u32 = 0x0001;
    const QUIET: u32 = 0x0002;
    const FROM_MEMORY: u32 = 0x0004;

    static PLAYING: Mutex<Vec<u8>> = Mutex::new(Vec::new());

    #[link(name = "winmm")]
    unsafe extern "system" {
        fn PlaySoundW(sound: *const c_void, module: *const c_void, flags: u32) -> i32;
    }

    pub fn play(wav: Vec<u8>) {
        let Ok(mut playing) = PLAYING.lock() else { return };
        unsafe { PlaySoundW(null(), null(), 0) };
        *playing = wav;
        unsafe { PlaySoundW(playing.as_ptr().cast(), null(), NOW | QUIET | FROM_MEMORY) };
    }
}

#[cfg(not(windows))]
mod speaker {
    use std::process::{Command, Stdio};
    use std::{env, fs, thread};

    const PLAYERS: &[(&str, &[&str])] = &[("afplay", &[]), ("pw-play", &[]), ("paplay", &[]), ("aplay", &["-q"])];

    pub fn play(wav: Vec<u8>) {
        let file = env::temp_dir().join("rust-quest.wav");
        if fs::write(&file, wav).is_err() {
            return;
        }
        for (player, args) in PLAYERS {
            let mut command = Command::new(player);
            command.args(*args).arg(&file).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
            if let Ok(mut child) = command.spawn() {
                thread::spawn(move || child.wait());
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_have_their_pitch() {
        assert_eq!((pitch("A4"), pitch("-")), (Some(440.0), Some(0.0)));
        assert!(pitch("C5").is_some_and(|c| (c - 523.25).abs() < 0.1));
        assert!(["H4", "C", "", "4"].iter().all(|note| pitch(note).is_none()));
    }

    #[test]
    fn every_tune_of_the_game_can_be_played() {
        let tunes = &crate::world::open().unwrap().tunes;
        assert!(tunes.len() > 10);
        for (name, notes) in tunes {
            let tune: Tune = notes.parse().unwrap_or_else(|problem| panic!("{name}: {problem}"));
            assert!(tune.samples().len() as u32 <= 3 * RATE, "{name} is too long");
        }
    }

    #[test]
    fn a_tune_becomes_a_sound_file() {
        let tune: Tune = "square 100 C5 -:2 E5".parse().unwrap();
        let wav = tune.wav();
        assert_eq!(tune.samples().len() as u32, RATE * 400 / 1000);
        assert_eq!(
            (&wav[..4], &wav[8..16], wav.len()),
            (&b"RIFF"[..], &b"WAVEfmt "[..], 44 + 2 * tune.samples().len())
        );
        assert!(tune.samples().iter().any(|sample| *sample > 1000));
        assert!("violin 100 C5".parse::<Tune>().is_err() && "square x C5".parse::<Tune>().is_err());
    }
}
