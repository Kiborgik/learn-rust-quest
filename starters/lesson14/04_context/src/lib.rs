use anyhow::{Context, Result};

pub fn read_level(save: &str) -> Result<u32> {
    let line = save.lines().find(|l| l.starts_with("level=")).context("no level line")?;
    let level: u32 = line["level=".len()..].trim().parse()?;
    Ok(level)
}

pub fn load_hero(name: &str, save: &str) -> Result<u32> {
    todo!()
}
