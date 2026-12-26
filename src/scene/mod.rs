mod boss;
mod campfire;
mod chest;
mod curtain;
mod disaster;
mod duel;
mod dungeon;
mod evolve;
mod hatch;
mod land;
mod letters;
mod parade;
mod portrait;
mod puzzle;
mod reef;
mod replay;
mod run;
mod sky;
mod story;
mod victory;

pub use boss::{Act, Boss};
pub use campfire::Campfire;
pub use chest::Treasure;
pub use curtain::Curtain;
pub use disaster::{Crash, RollOver, Tower};
pub use duel::{Blow, Duel, Fighter, Meter};
pub use dungeon::{Door, Dungeon};
pub use evolve::Evolve;
pub use hatch::Hatch;
pub use land::{Lands, Place};
pub use parade::Parade;
pub use portrait::Portrait;
pub use puzzle::Puzzle;
pub use reef::Reef;
pub use replay::{Replay, Take};
pub use run::{Clock, End, Run};
pub use sky::{Figure, Sky};
pub use story::{Story, words_in_ticks};
pub use victory::{Victory, climb};

pub fn ease(frame: usize, frames: usize) -> f32 {
    let part = (frame as f32 / frames.max(1) as f32).clamp(0.0, 1.0);
    1.0 - (1.0 - part).powi(3)
}

pub fn between(from: f32, to: f32, part: f32) -> f32 {
    from + (to - from) * part
}
