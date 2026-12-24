mod sky;

use rayon::prelude::*;
use sky::{Star, gaze};
use std::collections::HashMap;

pub fn total_light(stars: &[Star]) -> u32 {
    let mut total = 0;
    for star in stars {
        total += gaze(star);
    }
    total
}

pub fn brightest(stars: &[Star]) -> Option<&Star> {
    stars.iter().max_by_key(|star| gaze(star))
}

pub fn visible(stars: &[Star], light: u32) -> Vec<&str> {
    let mut names = Vec::new();
    for star in stars {
        if gaze(star) >= light {
            names.push(star.name.as_str());
        }
    }
    names
}

pub fn light_by_color(stars: &[Star]) -> HashMap<char, u32> {
    let mut light = HashMap::new();
    for star in stars {
        *light.entry(star.color).or_insert(0) += gaze(star);
    }
    light
}

pub fn patches(stars: &[Star], size: usize) -> Vec<u32> {
    stars.chunks(size).map(|patch| patch.iter().map(gaze).sum()).collect()
}
