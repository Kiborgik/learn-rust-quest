pub fn split(total: u32, n: u32) -> Vec<u32> {
    let share = total / n;
    vec![share; n as usize]
}

pub fn clamp_level(level: i64) -> u8 {
    (level.max(1) as u8).min(99)
}
