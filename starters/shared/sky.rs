use rayon::ThreadPoolBuilder;
use std::thread;
use std::time::{Duration, Instant};

pub struct Star {
    pub name: String,
    pub color: char,
    light: u32,
}

const TELESCOPES: usize = 8;
const ONE_GAZE: Duration = Duration::from_millis(2);

pub fn sky(stars: u32) -> Vec<Star> {
    let color = |i: u32| ['r', 'g', 'b'][i as usize % 3];
    (0..stars).map(|i| Star { name: format!("star {i}"), color: color(i), light: i * 37 % 101 }).collect()
}

pub fn gaze(star: &Star) -> u32 {
    thread::sleep(ONE_GAZE);
    star.light
}

pub fn gazes_long(job: impl FnOnce() + Send) -> u32 {
    let crew = ThreadPoolBuilder::new().num_threads(TELESCOPES).build().expect("eight telescopes");
    let start = Instant::now();
    (0..20).for_each(|_| thread::sleep(ONE_GAZE));
    let one = start.elapsed() / 20;
    let start = Instant::now();
    crew.install(job);
    (start.elapsed().as_micros() / one.as_micros().max(1)) as u32
}
