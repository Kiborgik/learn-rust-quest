use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
enum SaveError {
    Corrupt(ParseIntError),
    MissingHeader,
}

impl fmt::Display for SaveError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            SaveError::Corrupt(e) => write!(f, "corrupt save: {e}"),
            SaveError::MissingHeader => write!(f, "missing header"),
        }
    }
}

impl Error for SaveError {}

fn read_save(data: &str) -> Result<u32, SaveError> {
    let Some(number) = data.strip_prefix("SAVE:") else {
        return Err(SaveError::MissingHeader);
    };
    let level = number.parse::<u32>()?;
    Ok(level)
}

fn total_gold(save: &str, bonus: &str) -> Result<u32, SaveError> {
    let base = read_save(save)?;
    let extra: u32 = bonus.parse()?;
    Ok(base + extra)
}

fn main() -> Result<(), Box<dyn Error>> {
    println!("{}", total_gold("SAVE:100", "25")?);
    Ok(())
}
