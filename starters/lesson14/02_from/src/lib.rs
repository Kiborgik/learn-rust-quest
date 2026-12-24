use std::num::ParseIntError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SaveError {
    #[error("save file is empty")]
    Empty,
    #[error("bad level: {0}")]
    BadLevel(ParseIntError),
}

pub fn load_level(text: &str) -> Result<u32, SaveError> {
    let text = text.trim();
    if text.is_empty() {
        return Err(SaveError::Empty);
    }
    let level = text.parse::<u32>()?;
    Ok(level)
}
